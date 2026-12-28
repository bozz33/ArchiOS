/* ArchiOS R1-S v1: original Win32 synchronization probe. No install,
 * network, registry, privileged operations, named global objects or real data.
 * Each wait is bounded; the outer runner supplies a process timeout.
 */
#define WIN32_LEAN_AND_MEAN
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <stdio.h>
#include <stdint.h>

static unsigned failures;
static void record(const char *id, DWORD observed, DWORD expected, DWORD error) {
    int good = observed == expected && error == ERROR_SUCCESS;
    printf("{\"type\":\"case\",\"case\":\"%s\",\"status\":\"%s\","
           "\"observed\":%lu,\"expected\":%lu,\"error\":%lu}\n",
           id, good ? "pass" : "fail", (unsigned long)observed,
           (unsigned long)expected, (unsigned long)error);
    fflush(stdout);
    if (!good) failures++;
}
static int created(const char *id, HANDLE h) {
    DWORD error = h ? ERROR_SUCCESS : GetLastError();
    record(id, h != NULL, 1, error);
    return h != NULL;
}
static void boolean(const char *id, BOOL success) {
    DWORD error = success ? ERROR_SUCCESS : GetLastError();
    record(id, success != 0, 1, error);
}
static void wait_result(const char *id, DWORD observed, DWORD expected) {
    DWORD error = observed == WAIT_FAILED ? GetLastError() : ERROR_SUCCESS;
    record(id, observed, expected, error);
}
static void expect_error(const char *id, BOOL success, DWORD wanted) {
    DWORD actual = success ? ERROR_SUCCESS : GetLastError();
    /* Error is itself the observed semantic value; unexpected success is 0. */
    record(id, actual, wanted, ERROR_SUCCESS);
}
static void close_result(const char *id, HANDLE h) {
    boolean(id, CloseHandle(h));
}
static void metric(const char *id, ULONGLONG milliseconds) {
    printf("{\"type\":\"metric\",\"metric\":\"%s\",\"elapsed_ms\":%llu}\n",
           id, (unsigned long long)milliseconds);
    fflush(stdout);
}

static void s01(void) {
    HANDLE e = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (!created("S01.create", e)) return;
    wait_result("S01.initial", WaitForSingleObject(e, 0), WAIT_TIMEOUT);
    boolean("S01.set", SetEvent(e));
    wait_result("S01.first", WaitForSingleObject(e, 0), WAIT_OBJECT_0);
    wait_result("S01.second", WaitForSingleObject(e, 0), WAIT_OBJECT_0);
    boolean("S01.reset", ResetEvent(e));
    wait_result("S01.reset_wait", WaitForSingleObject(e, 0), WAIT_TIMEOUT);
    close_result("S01.close", e);
}
static void s02(void) {
    HANDLE e = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (!created("S02.create", e)) return;
    boolean("S02.set", SetEvent(e));
    wait_result("S02.first", WaitForSingleObject(e, 0), WAIT_OBJECT_0);
    wait_result("S02.consumed", WaitForSingleObject(e, 0), WAIT_TIMEOUT);
    close_result("S02.close", e);
}
static void s03(void) {
    HANDLE s = CreateSemaphoreW(NULL, 1, 2, NULL);
    if (!created("S03.create", s)) return;
    wait_result("S03.first", WaitForSingleObject(s, 0), WAIT_OBJECT_0);
    wait_result("S03.empty", WaitForSingleObject(s, 0), WAIT_TIMEOUT);
    LONG previous = -1;
    BOOL ok = ReleaseSemaphore(s, 2, &previous);
    boolean("S03.release_two", ok);
    if (ok) record("S03.previous", (DWORD)previous, 0, ERROR_SUCCESS);
    ok = ReleaseSemaphore(s, 1, NULL);
    expect_error("S03.overflow", ok, ERROR_TOO_MANY_POSTS);
    wait_result("S03.consume_one", WaitForSingleObject(s, 0), WAIT_OBJECT_0);
    wait_result("S03.consume_two", WaitForSingleObject(s, 0), WAIT_OBJECT_0);
    wait_result("S03.empty_again", WaitForSingleObject(s, 0), WAIT_TIMEOUT);
    close_result("S03.close", s);
}
static void s04(void) {
    HANDLE m = CreateMutexW(NULL, FALSE, NULL);
    if (!created("S04.create", m)) return;
    DWORD a = WaitForSingleObject(m, 0);
    wait_result("S04.acquire", a, WAIT_OBJECT_0);
    DWORD b = WaitForSingleObject(m, 0);
    wait_result("S04.recursive", b, WAIT_OBJECT_0);
    if (b == WAIT_OBJECT_0 || b == WAIT_ABANDONED_0)
        boolean("S04.release_inner", ReleaseMutex(m));
    if (a == WAIT_OBJECT_0 || a == WAIT_ABANDONED_0)
        boolean("S04.release_outer", ReleaseMutex(m));
    BOOL ok = ReleaseMutex(m);
    expect_error("S04.not_owner", ok, ERROR_NOT_OWNER);
    close_result("S04.close", m);
}
static DWORD WINAPI abandon_worker(LPVOID arg) {
    DWORD w = WaitForSingleObject((HANDLE)arg, 2000);
    return w; /* Normal thread termination while owning the mutex. */
}
static void s05(void) {
    HANDLE m = CreateMutexW(NULL, FALSE, NULL);
    if (!created("S05.create", m)) return;
    HANDLE thread = CreateThread(NULL, 0, abandon_worker, m, 0, NULL);
    if (!created("S05.thread", thread)) { CloseHandle(m); return; }
    DWORD joined = WaitForSingleObject(thread, 4000);
    wait_result("S05.join", joined, WAIT_OBJECT_0);
    if (joined != WAIT_OBJECT_0) ExitProcess(2); /* No live worker outlives handles. */
    DWORD code = 0;
    BOOL ok = GetExitCodeThread(thread, &code);
    boolean("S05.exit_code_read", ok);
    if (ok) record("S05.worker_acquired", code, WAIT_OBJECT_0, ERROR_SUCCESS);
    DWORD acquired = WaitForSingleObject(m, 0);
    wait_result("S05.abandoned", acquired, WAIT_ABANDONED_0);
    if (acquired == WAIT_ABANDONED_0 || acquired == WAIT_OBJECT_0)
        boolean("S05.release", ReleaseMutex(m));
    close_result("S05.close_thread", thread);
    close_result("S05.close_mutex", m);
}
static void s06(void) {
    HANDLE e[2] = {CreateEventW(NULL, FALSE, TRUE, NULL), NULL};
    if (!created("S06.create_first", e[0])) return;
    e[1] = CreateEventW(NULL, FALSE, TRUE, NULL);
    if (!created("S06.create_second", e[1])) { CloseHandle(e[0]); return; }
    wait_result("S06.lowest_index", WaitForMultipleObjects(2, e, FALSE, 0), WAIT_OBJECT_0);
    wait_result("S06.remaining_index", WaitForMultipleObjects(2, e, FALSE, 0), WAIT_OBJECT_0 + 1);
    wait_result("S06.empty", WaitForMultipleObjects(2, e, FALSE, 0), WAIT_TIMEOUT);
    close_result("S06.close_first", e[0]);
    close_result("S06.close_second", e[1]);
}
static void s07(void) {
    HANDLE e[2] = {CreateEventW(NULL, FALSE, TRUE, NULL), NULL};
    if (!created("S07.create_first", e[0])) return;
    e[1] = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (!created("S07.create_second", e[1])) { CloseHandle(e[0]); return; }
    wait_result("S07.incomplete", WaitForMultipleObjects(2, e, TRUE, 0), WAIT_TIMEOUT);
    wait_result("S07.first_preserved", WaitForSingleObject(e[0], 0), WAIT_OBJECT_0);
    boolean("S07.rearm_first", SetEvent(e[0]));
    boolean("S07.set_second", SetEvent(e[1]));
    wait_result("S07.all", WaitForMultipleObjects(2, e, TRUE, 0), WAIT_OBJECT_0);
    wait_result("S07.first_consumed", WaitForSingleObject(e[0], 0), WAIT_TIMEOUT);
    wait_result("S07.second_consumed", WaitForSingleObject(e[1], 0), WAIT_TIMEOUT);
    close_result("S07.close_first", e[0]);
    close_result("S07.close_second", e[1]);
}
static void s08(void) {
    HANDLE timer = CreateWaitableTimerW(NULL, FALSE, NULL);
    if (!created("S08.create", timer)) return;
    LARGE_INTEGER due;
    due.QuadPart = -100LL * 10000; /* 100 ms relative */
    ULONGLONG start = GetTickCount64();
    BOOL ok = SetWaitableTimer(timer, &due, 0, NULL, NULL, FALSE);
    boolean("S08.relative_set", ok);
    if (ok) {
        wait_result("S08.relative_wait", WaitForSingleObject(timer, 3000), WAIT_OBJECT_0);
        metric("S08.relative_wait", GetTickCount64() - start);
    }
    FILETIME now;
    GetSystemTimeAsFileTime(&now);
    ULARGE_INTEGER abs;
    abs.LowPart = now.dwLowDateTime;
    abs.HighPart = now.dwHighDateTime;
    due.QuadPart = (LONGLONG)(abs.QuadPart + 500ULL * 10000);
    start = GetTickCount64();
    ok = SetWaitableTimer(timer, &due, 0, NULL, NULL, FALSE);
    boolean("S08.absolute_set", ok);
    if (ok) {
        wait_result("S08.absolute_wait", WaitForSingleObject(timer, 3000), WAIT_OBJECT_0);
        metric("S08.absolute_wait", GetTickCount64() - start);
    }
    close_result("S08.close", timer);
}
static VOID CALLBACK apc(ULONG_PTR arg) {
    InterlockedIncrement((volatile LONG *)arg);
}
static void s09(void) {
    static volatile LONG delivered;
    delivered = 0;
    HANDLE e = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (!created("S09.create", e)) return;
    DWORD queued = QueueUserAPC(apc, GetCurrentThread(), (ULONG_PTR)&delivered);
    boolean("S09.queue", queued != 0);
    if (queued) wait_result("S09.alertable", WaitForSingleObjectEx(e, 2000, TRUE), WAIT_IO_COMPLETION);
    record("S09.delivered_once", (DWORD)delivered, 1, ERROR_SUCCESS);
    wait_result("S09.event_unchanged", WaitForSingleObject(e, 0), WAIT_TIMEOUT);
    close_result("S09.close", e);
}
#define WORKERS 4
#define ITERATIONS 256
struct work { HANDLE mutex; LONG *counter; };
static DWORD WINAPI stress_worker(LPVOID arg) {
    struct work *w = (struct work *)arg;
    for (unsigned i = 0; i < ITERATIONS; ++i) {
        if (WaitForSingleObject(w->mutex, 2000) != WAIT_OBJECT_0) return 1;
        ++*w->counter;
        if (!ReleaseMutex(w->mutex)) return 2;
    }
    return 0;
}
static void s10(void) {
    HANDLE m = CreateMutexW(NULL, FALSE, NULL);
    if (!created("S10.create", m)) return;
    HANDLE threads[WORKERS];
    LONG counter = 0;
    struct work work = {m, &counter};
    unsigned n = 0;
    DWORD create_error = ERROR_SUCCESS;
    for (; n < WORKERS; ++n) {
        threads[n] = CreateThread(NULL, 0, stress_worker, &work, 0, NULL);
        if (!threads[n]) { create_error = GetLastError(); break; }
    }
    record("S10.thread_count", n, WORKERS, create_error);
    if (n) {
        ULONGLONG start = GetTickCount64();
        DWORD joined = WaitForMultipleObjects(n, threads, TRUE, 12000);
        wait_result("S10.join", joined, WAIT_OBJECT_0);
        metric("S10.join", GetTickCount64() - start);
        if (joined != WAIT_OBJECT_0) ExitProcess(2);
        unsigned passed = 0, closed = 0;
        DWORD first_error = ERROR_SUCCESS;
        for (unsigned i = 0; i < n; ++i) {
            DWORD code = 1;
            BOOL read = GetExitCodeThread(threads[i], &code);
            if (!read && !first_error) first_error = GetLastError();
            if (read && !code) passed++;
            if (CloseHandle(threads[i])) closed++;
            else if (!first_error) first_error = GetLastError();
        }
        record("S10.workers_ok", passed, WORKERS, first_error);
        record("S10.threads_closed", closed, WORKERS, first_error);
    }
    record("S10.counter", (DWORD)counter, WORKERS * ITERATIONS, ERROR_SUCCESS);
    close_result("S10.close_mutex", m);
}
static void s11(void) {
    HANDLE e = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (!created("S11.create", e)) return;
    HANDLE restricted = NULL;
    BOOL ok = DuplicateHandle(GetCurrentProcess(), e, GetCurrentProcess(), &restricted,
                              SYNCHRONIZE, FALSE, 0);
    boolean("S11.duplicate", ok);
    if (ok) {
        BOOL forbidden = SetEvent(restricted);
        expect_error("S11.modify_denied", forbidden, ERROR_ACCESS_DENIED);
        wait_result("S11.not_signaled", WaitForSingleObject(restricted, 0), WAIT_TIMEOUT);
        boolean("S11.original_set", SetEvent(e));
        wait_result("S11.wait_allowed", WaitForSingleObject(restricted, 0), WAIT_OBJECT_0);
        close_result("S11.close_restricted", restricted);
    }
    close_result("S11.close_original", e);
}
int main(void) {
    HMODULE ntdll = GetModuleHandleW(L"ntdll.dll");
    int is_wine = ntdll && GetProcAddress(ntdll, "wine_get_version") != NULL;
    printf("{\"type\":\"meta\",\"schema\":1,\"suite\":\"R1-S-v1\","
           "\"pointer_bits\":%u,\"wine_detected\":%s}\n",
           (unsigned)(sizeof(void *) * 8), is_wine ? "true" : "false");
    fflush(stdout);
    s01(); s02(); s03(); s04(); s05(); s06(); s07(); s08(); s09(); s10(); s11();
    printf("{\"type\":\"summary\",\"failures\":%u}\n", failures);
    return failures ? 1 : 0;
}
