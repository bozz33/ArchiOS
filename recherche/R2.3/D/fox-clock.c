/* Diagnostic only, restricted to a disposable Xfe process. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <X11/Xlib.h>
int XUngrabPointer(Display *dpy, Time stamp)
{
    int (*real_ungrab)(Display *,Time) = dlsym(RTLD_NEXT, "XUngrabPointer");
    if (!real_ungrab) abort();
    fprintf(stderr, "D2 ungrab %lu -> CurrentTime\n", stamp);
    return real_ungrab(dpy, CurrentTime);
}
