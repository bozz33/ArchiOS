#!/usr/bin/env python3
"""Native Linux diagnostic fixture, not a Windows/Wine compatibility test.

Uses ctypes for installed Vulkan/EGL/OpenCL loader APIs and local ffmpeg
for synthetic, lossless media fixtures. Does not install drivers, use a
display server, open a microphone, or execute a Windows binary.
"""
import ctypes as C
import glob
import hashlib
import json
import os
import platform
import shutil
import struct
import subprocess
import tempfile
from pathlib import Path

U32 = C.c_uint32
I32 = C.c_int32
P = C.c_void_p
I = C.c_int
F = C.c_float


def function(lib, name, result, *args):
    f = getattr(lib, name)
    f.restype = result
    f.argtypes = args
    return f


class VkApplicationInfo(C.Structure):
    _fields_ = [
        ("sType", U32), ("pNext", P), ("pApplicationName", C.c_char_p),
        ("applicationVersion", U32), ("pEngineName", C.c_char_p),
        ("engineVersion", U32), ("apiVersion", U32),
    ]


class VkInstanceCreateInfo(C.Structure):
    _fields_ = [
        ("sType", U32), ("pNext", P), ("flags", U32),
        ("pApplicationInfo", C.POINTER(VkApplicationInfo)),
        ("enabledLayerCount", U32), ("ppEnabledLayerNames", P),
        ("enabledExtensionCount", U32), ("ppEnabledExtensionNames", P),
    ]


def vk_version(v):
    return f"{(v >> 22) & 0x7f}.{(v >> 12) & 0x3ff}.{v & 0xfff}"


def vulkan():
    try:
        lib = C.CDLL("libvulkan.so.1")
    except OSError as e:
        return {"status": "blocked", "reason": str(e)}
    version = U32(1 << 22)
    version_rc = None
    if hasattr(lib, "vkEnumerateInstanceVersion"):
        enum = function(lib, "vkEnumerateInstanceVersion", I32, C.POINTER(U32))
        version_rc = enum(C.byref(version))
    create = function(lib, "vkCreateInstance", I32, C.POINTER(VkInstanceCreateInfo), P, C.POINTER(P))
    enumerate_devices = function(lib, "vkEnumeratePhysicalDevices", I32, P, C.POINTER(U32), P)
    destroy = function(lib, "vkDestroyInstance", None, P, P)
    # Request the minimum API only to test discovery; not a feature gate.
    app = VkApplicationInfo(0, None, b"WCE-R0.6-discovery", 1, b"WCE", 1, 1 << 22)
    ci = VkInstanceCreateInfo(1, None, 0, C.pointer(app), 0, None, 0, None)
    instance = P()
    rc = create(C.byref(ci), None, C.byref(instance))
    result = {"loader": "libvulkan.so.1", "loader_instance_version": vk_version(version.value),
              "loader_version_query_result": version_rc,
              "requested_instance_version": "1.0.0", "create_instance_result": rc,
              "physical_device_count": None, "windows_qualification": False}
    if rc != 0:
        return result | {"status": "blocked", "reason": "Vulkan instance creation failed"}
    try:
        n = U32()
        rc = enumerate_devices(instance, C.byref(n), None)
        return result | {"status": "pass_discovery" if rc == 0 and n.value else "blocked",
                         "enumerate_result": rc, "physical_device_count": n.value,
                         "reason": None if rc == 0 and n.value else "no usable device from enumeration"}
    finally:
        destroy(instance, None)


def opencl():
    try:
        lib = C.CDLL("libOpenCL.so.1")
    except OSError as e:
        return {"status": "blocked", "reason": str(e)}
    count = U32()
    get_platforms = function(lib, "clGetPlatformIDs", I32, U32, P, C.POINTER(U32))
    rc = get_platforms(0, None, C.byref(count))
    return {"loader": "libOpenCL.so.1", "result": rc, "platform_count": count.value,
            "status": "pass_discovery" if rc == 0 and count.value else "blocked",
            "windows_qualification": False}


def egl_gl():
    # Restrict only THIS process to software rendering before EGL initialization.
    os.environ["LIBGL_ALWAYS_SOFTWARE"] = "1"
    os.environ["EGL_PLATFORM"] = "surfaceless"
    try:
        egl = C.CDLL("libEGL.so.1")
        gl = C.CDLL("libGLESv2.so.2")
    except OSError as e:
        return {"status": "blocked", "reason": str(e)}
    get_display = function(egl, "eglGetPlatformDisplay", P, U32, P, P)
    init = function(egl, "eglInitialize", U32, P, C.POINTER(I), C.POINTER(I))
    choose = function(egl, "eglChooseConfig", U32, P, C.POINTER(I), C.POINTER(P), I, C.POINTER(I))
    bind = function(egl, "eglBindAPI", U32, U32)
    create_surface = function(egl, "eglCreatePbufferSurface", P, P, P, C.POINTER(I))
    create_context = function(egl, "eglCreateContext", P, P, P, P, C.POINTER(I))
    make = function(egl, "eglMakeCurrent", U32, P, P, P, P)
    destroy_context = function(egl, "eglDestroyContext", U32, P, P)
    destroy_surface = function(egl, "eglDestroySurface", U32, P, P)
    terminate = function(egl, "eglTerminate", U32, P)
    get_error = function(egl, "eglGetError", I)
    display = get_display(0x31DD, None, None)  # EGL_PLATFORM_SURFACELESS_MESA
    major, minor = I(), I()
    if not display or not init(display, C.byref(major), C.byref(minor)):
        return {"status": "blocked", "reason": "surfaceless EGL unavailable", "egl_error": hex(get_error())}
    surface = context = None
    try:
        # RGBA8 pbuffer + OpenGL ES 2, no window system.
        attrs = (I * 13)(0x3033, 1, 0x3040, 4, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, 0x3038)
        config, count = P(), I()
        if not choose(display, attrs, C.byref(config), 1, C.byref(count)) or count.value != 1:
            raise RuntimeError("no RGBA8 pbuffer config")
        if not bind(0x30A0):  # EGL_OPENGL_ES_API
            raise RuntimeError("eglBindAPI")
        surface = create_surface(display, config, (I * 5)(0x3057, 4, 0x3056, 4, 0x3038))
        context = create_context(display, config, None, (I * 3)(0x3098, 2, 0x3038))
        if not surface or not context or not make(display, surface, surface, context):
            raise RuntimeError("context, pbuffer or make-current")
        get_string = function(gl, "glGetString", C.c_char_p, U32)
        clear_color = function(gl, "glClearColor", None, F, F, F, F)
        clear = function(gl, "glClear", None, U32)
        enable = function(gl, "glEnable", None, U32)
        disable = function(gl, "glDisable", None, U32)
        scissor = function(gl, "glScissor", None, I, I, I, I)
        read = function(gl, "glReadPixels", None, I, I, I, I, U32, U32, P)
        glerror = function(gl, "glGetError", U32)
        clear_color(1, 0, 0, 1)
        clear(0x4000)
        enable(0x0C11)
        scissor(2, 0, 2, 4)
        clear_color(0, 0, 1, 1)
        clear(0x4000)
        disable(0x0C11)
        pixels = (C.c_ubyte * 64)()
        read(0, 0, 4, 4, 0x1908, 0x1401, pixels)
        expected = (bytes((255, 0, 0, 255)) * 2 + bytes((0, 0, 255, 255)) * 2) * 4
        observed = bytes(pixels)
        err = glerror()
        def glstr(key):
            return (get_string(key) or b"").decode("utf-8", "replace")
        return {"status": "pass" if observed == expected and err == 0 else "fail",
                "egl_version": f"{major.value}.{minor.value}", "gl_version": glstr(0x1F02),
                "renderer": glstr(0x1F01), "vendor": glstr(0x1F00),
                "pixel_bytes": len(observed), "pixel_exact_match": observed == expected,
                "gl_error": err, "pixel_sha256": hashlib.sha256(observed).hexdigest(),
                "software_requested": True, "windows_qualification": False}
    except RuntimeError as e:
        return {"status": "blocked", "reason": str(e), "egl_error": hex(get_error())}
    finally:
        make(display, None, None, None)
        if context:
            destroy_context(display, context)
        if surface:
            destroy_surface(display, surface)
        terminate(display)


def media():
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        return {"video": {"status": "blocked"}, "audio_fixture": {"status": "blocked"}}
    def run(args, **kw):
        return subprocess.run([ffmpeg, "-hide_banner", "-loglevel", "error", "-nostdin", *args],
                              timeout=30, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, **kw)
    # Deterministic byte fixtures, not user media and not music.
    rgb = bytes((i * 37 + i // 17) % 256 for i in range(16 * 16 * 3 * 4))
    pcm = b"".join(struct.pack("<h", (i * 257) % 65536 - 32768) for i in range(4096))
    results = {}
    with tempfile.TemporaryDirectory(prefix="wce-r06-") as d:
        v = str(Path(d) / "fixture.mkv")
        a = str(Path(d) / "fixture.flac")
        for label, payload, enc, dec in [
            ("video", rgb,
             ["-f","rawvideo","-pix_fmt","rgb24","-s","16x16","-r","4","-i","pipe:0",
              "-c:v","ffv1","-pix_fmt","bgr0","-threads","1",v],
             ["-i",v,"-f","rawvideo","-pix_fmt","rgb24","-threads","1","pipe:1"]),
            ("audio_fixture", pcm,
             ["-f","s16le","-ar","48000","-ac","1","-i","pipe:0","-c:a","flac",a],
             ["-i",a,"-f","s16le","-acodec","pcm_s16le","pipe:1"]),
        ]:
            try:
                run(enc, input=payload)
                decoded = run(dec).stdout
                results[label] = {"status": "pass" if decoded == payload else "fail",
                                  "input_bytes": len(payload), "decoded_bytes": len(decoded),
                                  "exact_match": decoded == payload,
                                  "input_sha256": hashlib.sha256(payload).hexdigest(),
                                  "decoded_sha256": hashlib.sha256(decoded).hexdigest(),
                                  "windows_qualification": False}
            except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as e:
                results[label] = {"status": "blocked", "reason": str(e)}
    return results


def main():
    report = {
        "scope": "native Linux only; no Wine, Windows, DirectX or GPU performance certification",
        "kernel": platform.release(), "architecture": platform.machine(),
        "python": platform.python_version(),
        "drm_render_nodes": glob.glob("/dev/dri/renderD*"),
        "vulkan_icd_manifests_common_paths": sorted(glob.glob("/usr/share/vulkan/icd.d/*.json") +
                                                   glob.glob("/etc/vulkan/icd.d/*.json")),
        "opencl_icd_common_paths": sorted(glob.glob("/etc/OpenCL/vendors/*.icd")),
        "vulkan": vulkan(),
        "opencl": opencl(),
        "egl_gles_software": egl_gl(),
        "media": media(),
    }
    print(json.dumps(report, indent=2, ensure_ascii=True))
    # Blocked discovery is not a functional pass; nonzero on actual assertion failure.
    outcomes = [report["vulkan"], report["opencl"], report["egl_gles_software"], *report["media"].values()]
    return int(any(x.get("status") == "fail" for x in outcomes))


if __name__ == "__main__":
    raise SystemExit(main())
