/*
 * ArchiOS R0.7 — unprivileged, disposable Linux capability probe.
 * No writes outside a fresh temporary directory, no mounting, no hardware
 * or boot settings modified. Each restrictive operation runs in a child.
 * Results are observations of the current sandbox, not OS qualification.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/landlock.h>
#include <linux/seccomp.h>
#include <sched.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

#if !defined(__x86_64__)
#error "The R0.7 native probe is scoped to x86-64 Linux."
#endif

static void result(const char *test, const char *status, int rc, int err) {
    printf("{\"test\":\"%s\",\"status\":\"%s\",\"result\":%d,\"errno\":%d}\n",
        test, status, rc, err);
    fflush(stdout);
}
static int landlock_version(void) {
    errno = 0;
    int version = (int)syscall(SYS_landlock_create_ruleset, NULL, 0,
                               LANDLOCK_CREATE_RULESET_VERSION);
    int err = errno;
    result("landlock_abi", version >= 1 ? "pass" : "blocked", version, err);
    return version;
}
static int create_fixture(const char *path) {
    int fd = open(path, O_CREAT | O_EXCL | O_WRONLY | O_CLOEXEC, 0600);
    if (fd < 0) return -1;
    int ok = write(fd, "fixture", 7) == 7;
    int closed = close(fd);
    return ok && !closed ? 0 : -1;
}
static int verify_landlock(const char *allowed, const char *denied) {
    const unsigned long long rights = LANDLOCK_ACCESS_FS_READ_FILE |
                                      LANDLOCK_ACCESS_FS_WRITE_FILE;
    struct landlock_ruleset_attr attr = {.handled_access_fs = rights};
    int rules = (int)syscall(SYS_landlock_create_ruleset, &attr, sizeof(attr), 0);
    if (rules < 0) { result("landlock_path_isolation", "blocked", -1, errno); return 0; }
    int pathfd = open(allowed, O_PATH | O_CLOEXEC);
    if (pathfd < 0) { result("landlock_path_isolation", "error", -1, errno); close(rules); return 1; }
    struct landlock_path_beneath_attr path = {.allowed_access = rights, .parent_fd = pathfd};
    int rc = (int)syscall(SYS_landlock_add_rule, rules,
                          LANDLOCK_RULE_PATH_BENEATH, &path, 0);
    int err = errno;
    close(pathfd);
    if (rc < 0) { result("landlock_path_isolation", "blocked", rc, err); close(rules); return 0; }
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) < 0 ||
        syscall(SYS_landlock_restrict_self, rules, 0) < 0) {
        result("landlock_path_isolation", "blocked", -1, errno);
        close(rules); return 0;
    }
    close(rules);
    int ar = open(allowed, O_RDONLY | O_CLOEXEC);
    int aw = open(allowed, O_WRONLY | O_CLOEXEC);
    errno = 0;
    int dr = open(denied, O_RDONLY | O_CLOEXEC);
    int drerr = errno;
    errno = 0;
    int dw = open(denied, O_WRONLY | O_CLOEXEC);
    int dwerr = errno;
    int ok = ar >= 0 && aw >= 0 && dr < 0 && dw < 0 &&
        drerr == EACCES && dwerr == EACCES;
    if (ar >= 0) close(ar);
    if (aw >= 0) close(aw);
    if (dr >= 0) close(dr);
    if (dw >= 0) close(dw);
    result("landlock_path_isolation", ok ? "pass" : "fail", ok, !ok ? drerr : 0);
    return !ok;
}
static int seccomp_child(void) {
    struct sock_filter insns[] = {
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch)),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_X86_64, 1, 0),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_KILL_PROCESS),
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_getppid, 0, 1),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | EPERM),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
    };
    struct sock_fprog prog = {.len = sizeof(insns)/sizeof(insns[0]), .filter = insns};
    /* First show the syscall was allowed before installing our own filter. */
    errno = 0;
    long before = syscall(SYS_getppid);
    if (before <= 0) { result("seccomp_child_filter", "blocked", (int)before, errno); return 0; }
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) < 0 ||
        prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog) < 0) {
        result("seccomp_child_filter", "blocked", -1, errno); return 0;
    }
    errno = 0;
    long after = syscall(SYS_getppid);
    int err = errno;
    long control = syscall(SYS_getpid);
    int ok = after == -1 && err == EPERM && control > 0;
    result("seccomp_child_filter", ok ? "pass" : "fail", (int)after, err);
    return !ok;
}
static int userns_child(void) {
    errno = 0;
    int rc = unshare(CLONE_NEWUSER);
    int err = errno;
    result("user_namespace", rc == 0 ? "pass" : "blocked", rc, err);
    return 0; /* no mount or namespace mapping attempted */
}
static int isolated(int (*fn)(void)) {
    pid_t pid = fork();
    if (!pid) _exit(fn());
    if (pid < 0) { result("fork", "error", -1, errno); return 1; }
    int status;
    if (waitpid(pid, &status, 0) < 0 || !WIFEXITED(status)) {
        result("child_exit", "error", -1, 0); return 1;
    }
    return WEXITSTATUS(status) != 0;
}
int main(void) {
    int failed = 0;
    int abi = landlock_version();
    if (abi >= 1) {
        char dir[] = "/tmp/archios-r07-XXXXXX";
        char allowed[256], denied[256];
        if (!mkdtemp(dir)) { result("fixture", "error", -1, errno); return 1; }
        snprintf(allowed, sizeof(allowed), "%s/allowed", dir);
        snprintf(denied, sizeof(denied), "%s/denied", dir);
        if (create_fixture(allowed) || create_fixture(denied)) {
            result("fixture", "error", -1, errno); failed++;
        } else {
            pid_t pid = fork();
            if (!pid) _exit(verify_landlock(allowed, denied));
            if (pid < 0) { result("fork", "error", -1, errno); failed++; }
            else {
                int s;
                if (waitpid(pid, &s, 0) < 0 || !WIFEXITED(s)) {
                    result("child_exit", "error", -1, 0); failed++;
                } else failed += WEXITSTATUS(s) != 0;
            }
        }
        unlink(allowed); unlink(denied); rmdir(dir);
    } else result("landlock_path_isolation", "blocked", -1, 0);
    failed += isolated(seccomp_child);
    failed += isolated(userns_child);
    /* This is a diagnostic probe: blocked capabilities are not assertion failures. */
    return failed ? 1 : 0;
}
