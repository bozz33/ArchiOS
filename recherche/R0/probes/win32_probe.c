/*
 * Minimal, non-invasive Win32 behavioural probe.
 * Build on Windows: cl /nologo /W4 win32_probe.c
 * Build with MinGW-w64: x86_64-w64-mingw32-gcc -Wall -Wextra -O2 win32_probe.c -o win32_probe.exe
 * Run on Windows directly and on Linux via Wine. NO VIRTUAL MACHINE.
 * Public Win32 APIs only. Do not use as an overall compatibility score.
 */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>

static int failures = 0;
static void log_result(const char *id, int ok, unsigned long observed, unsigned long expected)
{
    printf("{\"case\":\"%s\",\"ok\":%s,\"observed\":%lu,\"expected\":%lu}\n",
           id, ok ? "true" : "false", observed, expected);
    if (!ok) failures++;
}

static void test_sync(void)
{
    HANDLE ev = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (!ev) { log_result("sync.event_created", 0, GetLastError(), 0); return; }
    DWORD result = WaitForSingleObject(ev, 0);
    log_result("sync.initial_timeout", result == WAIT_TIMEOUT, result, WAIT_TIMEOUT);
    BOOL signaled = SetEvent(ev);
    log_result("sync.set_event", signaled != 0, (unsigned long)(signaled != 0), 1);
    result = WaitForSingleObject(ev, 0);
    log_result("sync.signaled_wait", result == WAIT_OBJECT_0, result, WAIT_OBJECT_0);
    BOOL reset = ResetEvent(ev);
    log_result("sync.reset_event", reset != 0, (unsigned long)(reset != 0), 1);
    result = WaitForSingleObject(ev, 0);
    log_result("sync.reset_timeout", result == WAIT_TIMEOUT, result, WAIT_TIMEOUT);
    CloseHandle(ev);
}

static void test_file_sharing(void)
{
    WCHAR dir[MAX_PATH + 1];
    WCHAR path[MAX_PATH + 1];
    DWORD n = GetTempPathW(MAX_PATH, dir);
    if (!n || n >= MAX_PATH) {
        log_result("file.temp_path", 0, (unsigned long)n, 1);
        return;
    }
    if (!GetTempFileNameW(dir, L"wcp", 0, path)) {
        log_result("file.temp_name", 0, GetLastError(), 1);
        return;
    }
    HANDLE first = CreateFileW(path, GENERIC_READ | GENERIC_WRITE,
                               FILE_SHARE_READ, NULL, OPEN_EXISTING,
                               FILE_ATTRIBUTE_NORMAL, NULL);
    if (first == INVALID_HANDLE_VALUE) {
        log_result("file.first_handle", 0, GetLastError(), 0);
        DeleteFileW(path);
        return;
    }
    log_result("file.first_handle", 1, 1, 1);
    SetLastError(ERROR_SUCCESS);
    HANDLE second = CreateFileW(path, GENERIC_WRITE,
                                FILE_SHARE_READ | FILE_SHARE_WRITE,
                                NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    DWORD error = (second == INVALID_HANDLE_VALUE) ? GetLastError() : ERROR_SUCCESS;
    log_result("file.write_share_denied",
               second == INVALID_HANDLE_VALUE && error == ERROR_SHARING_VIOLATION,
               error, ERROR_SHARING_VIOLATION);
    if (second != INVALID_HANDLE_VALUE) CloseHandle(second);
    CloseHandle(first);
    BOOL removed = DeleteFileW(path);
    log_result("file.cleanup", removed != 0, (unsigned long)(removed != 0), 1);
}

static void test_handles(void)
{
    HANDLE ev = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (!ev) { log_result("handles.create", 0, GetLastError(), 0); return; }
    HANDLE copy = NULL;
    BOOL ok = DuplicateHandle(GetCurrentProcess(), ev, GetCurrentProcess(),
                              &copy, 0, FALSE, DUPLICATE_SAME_ACCESS);
    log_result("handles.duplicate", ok != 0, (unsigned long)(ok != 0), 1);
    if (ok) {
        BOOL closed = CloseHandle(copy);
        log_result("handles.close_duplicate", closed != 0, (unsigned long)(closed != 0), 1);
    }
    BOOL closed_original = CloseHandle(ev);
    log_result("handles.close_original", closed_original != 0, (unsigned long)(closed_original != 0), 1);
}

int main(void)
{
    test_sync();
    test_file_sharing();
    test_handles();
    return failures ? 1 : 0;
}
