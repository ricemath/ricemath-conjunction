/* Host helper for the gate: Wine 10 creates its server directory at
   /run/user/<uid>/wine and stops when that directory cannot be created.
   The socket path must stay short, so this redirect maps it to /tmp.
   It is a Linux preload, not part of the XLL. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>

static char prefix[64];
static const char repl[] = "/tmp/ricemath-xll-wine";

__attribute__((constructor)) static void init_prefix(void) {
    snprintf(prefix, sizeof prefix, "/run/user/%u/wine", (unsigned)getuid());
    mkdir(repl, 0700);
}

static const char *rewrite(const char *path, char *buf, size_t size) {
    size_t n;
    if (!path) return path;
    n = strlen(prefix);
    if (strncmp(path, prefix, n) != 0) return path;
    if (path[n] != '\0' && path[n] != '/') return path;
    snprintf(buf, size, "%s%s", repl, path + n);
    return buf;
}

int mkdir(const char *path, mode_t mode) {
    static int (*real_mkdir)(const char *, mode_t) = 0;
    char buf[4096];
    if (!real_mkdir) real_mkdir = dlsym(RTLD_NEXT, "mkdir");
    return real_mkdir(rewrite(path, buf, sizeof buf), mode);
}

int chdir(const char *path) {
    static int (*real_chdir)(const char *) = 0;
    char buf[4096];
    if (!real_chdir) real_chdir = dlsym(RTLD_NEXT, "chdir");
    return real_chdir(rewrite(path, buf, sizeof buf));
}

int open(const char *path, int flags, ...) {
    static int (*real_open)(const char *, int, ...) = 0;
    char buf[4096];
    mode_t mode = 0;
    if (!real_open) real_open = dlsym(RTLD_NEXT, "open");
    path = rewrite(path, buf, sizeof buf);
    if (flags & O_CREAT) {
        va_list ap;
        va_start(ap, flags);
        mode = (mode_t)va_arg(ap, int);
        va_end(ap);
        return real_open(path, flags, mode);
    }
    return real_open(path, flags);
}

int openat(int dirfd, const char *path, int flags, ...) {
    static int (*real_openat)(int, const char *, int, ...) = 0;
    char buf[4096];
    mode_t mode = 0;
    if (!real_openat) real_openat = dlsym(RTLD_NEXT, "openat");
    path = rewrite(path, buf, sizeof buf);
    if (flags & O_CREAT) {
        va_list ap;
        va_start(ap, flags);
        mode = (mode_t)va_arg(ap, int);
        va_end(ap);
        return real_openat(dirfd, path, flags, mode);
    }
    return real_openat(dirfd, path, flags);
}

int stat(const char *path, struct stat *st) {
    static int (*real_stat)(const char *, struct stat *) = 0;
    char buf[4096];
    if (!real_stat) real_stat = dlsym(RTLD_NEXT, "stat");
    return real_stat(rewrite(path, buf, sizeof buf), st);
}

int lstat(const char *path, struct stat *st) {
    static int (*real_lstat)(const char *, struct stat *) = 0;
    char buf[4096];
    if (!real_lstat) real_lstat = dlsym(RTLD_NEXT, "lstat");
    return real_lstat(rewrite(path, buf, sizeof buf), st);
}

int __xstat(int ver, const char *path, struct stat *st) {
    static int (*real___xstat)(int, const char *, struct stat *) = 0;
    char buf[4096];
    if (!real___xstat) real___xstat = dlsym(RTLD_NEXT, "__xstat");
    return real___xstat(ver, rewrite(path, buf, sizeof buf), st);
}

int __lxstat(int ver, const char *path, struct stat *st) {
    static int (*real___lxstat)(int, const char *, struct stat *) = 0;
    char buf[4096];
    if (!real___lxstat) real___lxstat = dlsym(RTLD_NEXT, "__lxstat");
    return real___lxstat(ver, rewrite(path, buf, sizeof buf), st);
}

int unlink(const char *path) {
    static int (*real_unlink)(const char *) = 0;
    char buf[4096];
    if (!real_unlink) real_unlink = dlsym(RTLD_NEXT, "unlink");
    return real_unlink(rewrite(path, buf, sizeof buf));
}

int rmdir(const char *path) {
    static int (*real_rmdir)(const char *) = 0;
    char buf[4096];
    if (!real_rmdir) real_rmdir = dlsym(RTLD_NEXT, "rmdir");
    return real_rmdir(rewrite(path, buf, sizeof buf));
}

int chmod(const char *path, mode_t mode) {
    static int (*real_chmod)(const char *, mode_t) = 0;
    char buf[4096];
    if (!real_chmod) real_chmod = dlsym(RTLD_NEXT, "chmod");
    return real_chmod(rewrite(path, buf, sizeof buf), mode);
}

int access(const char *path, int mode) {
    static int (*real_access)(const char *, int) = 0;
    char buf[4096];
    if (!real_access) real_access = dlsym(RTLD_NEXT, "access");
    return real_access(rewrite(path, buf, sizeof buf), mode);
}

int fstatat(int dirfd, const char *path, struct stat *st, int flags) {
    static int (*real_fstatat)(int, const char *, struct stat *, int) = 0;
    char buf[4096];
    if (!real_fstatat) real_fstatat = dlsym(RTLD_NEXT, "fstatat");
    return real_fstatat(dirfd, rewrite(path, buf, sizeof buf), st, flags);
}

int unlinkat(int dirfd, const char *path, int flags) {
    static int (*real_unlinkat)(int, const char *, int) = 0;
    char buf[4096];
    if (!real_unlinkat) real_unlinkat = dlsym(RTLD_NEXT, "unlinkat");
    return real_unlinkat(dirfd, rewrite(path, buf, sizeof buf), flags);
}

int mkdirat(int dirfd, const char *path, mode_t mode) {
    static int (*real_mkdirat)(int, const char *, mode_t) = 0;
    char buf[4096];
    if (!real_mkdirat) real_mkdirat = dlsym(RTLD_NEXT, "mkdirat");
    return real_mkdirat(dirfd, rewrite(path, buf, sizeof buf), mode);
}

int bind(int fd, const struct sockaddr *addr, socklen_t len) {
    static int (*real_bind)(int, const struct sockaddr *, socklen_t) = 0;
    char pathbuf[4096];
    struct sockaddr_un copy;
    const char *rewritten;
    if (!real_bind) real_bind = dlsym(RTLD_NEXT, "bind");
    if (addr && addr->sa_family == AF_UNIX && len >= sizeof(sa_family_t)) {
        const struct sockaddr_un *un = (const struct sockaddr_un *)addr;
        memset(&copy, 0, sizeof copy);
        copy.sun_family = AF_UNIX;
        rewritten = rewrite(un->sun_path, pathbuf, sizeof pathbuf);
        snprintf(copy.sun_path, sizeof copy.sun_path, "%s", rewritten);
        return real_bind(fd, (struct sockaddr *)&copy, sizeof copy);
    }
    return real_bind(fd, addr, len);
}

int connect(int fd, const struct sockaddr *addr, socklen_t len) {
    static int (*real_connect)(int, const struct sockaddr *, socklen_t) = 0;
    char pathbuf[4096];
    struct sockaddr_un copy;
    const char *rewritten;
    if (!real_connect) real_connect = dlsym(RTLD_NEXT, "connect");
    if (addr && addr->sa_family == AF_UNIX) {
        const struct sockaddr_un *un = (const struct sockaddr_un *)addr;
        memset(&copy, 0, sizeof copy);
        copy.sun_family = AF_UNIX;
        rewritten = rewrite(un->sun_path, pathbuf, sizeof pathbuf);
        snprintf(copy.sun_path, sizeof copy.sun_path, "%s", rewritten);
        return real_connect(fd, (struct sockaddr *)&copy, sizeof copy);
    }
    return real_connect(fd, addr, len);
}
