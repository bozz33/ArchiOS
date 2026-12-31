/* Passive observer for the isolated XWayland display. */
#include <X11/Xlib.h>
#include <X11/extensions/Xfixes.h>
#include <stdio.h>
#include <time.h>
#include <poll.h>

static long long now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return 1000LL*t.tv_sec + t.tv_nsec/1000000;
}

int main(void) {
    Display *d = XOpenDisplay(NULL);
    int base, err;
    if (!d || !XFixesQueryExtension(d,&base,&err)) return 1;
    Window root = DefaultRootWindow(d);
    Atom a = XInternAtom(d,"XdndSelection",False);
    XFixesSelectSelectionInput(d,root,a,XFixesSetSelectionOwnerNotifyMask |
        XFixesSelectionWindowDestroyNotifyMask | XFixesSelectionClientCloseNotifyMask);
    XSelectInput(d,root,SubstructureNotifyMask);
    XSync(d,False);
    setvbuf(stdout,NULL,_IOLBF,0);
    printf("%lld initial %lx\n",now(),XGetSelectionOwner(d,a));
    for (;;) {
        XEvent e;
        XNextEvent(d,&e);
        if (e.type==base+XFixesSelectionNotify) {
            XFixesSelectionNotifyEvent *s=(void*)&e;
            Window r,c;
            int x,y,u,v;
            unsigned mask;
            if (!XQueryPointer(d,root,&r,&c,&x,&y,&u,&v,&mask)) return 2;
            printf("%lld owner %lx server=%lu x=%d y=%d button=%d child=%lx\n",
                   now(),s->owner,s->timestamp,x,y,!!(mask&Button1Mask),c);
        } else if (e.type==ConfigureNotify) {
            XConfigureEvent *w=&e.xconfigure;
            if (w->override_redirect)
                printf("%lld geometry %lx %dx%d%+d%+d\n",now(),w->window,w->width,w->height,w->x,w->y);
        } else if (e.type==MapNotify || e.type==UnmapNotify || e.type==DestroyNotify)
            printf("%lld %s %lx\n",now(),e.type==MapNotify?"map":e.type==UnmapNotify?"unmap":"destroy",
                   e.type==MapNotify?e.xmap.window:e.type==UnmapNotify?e.xunmap.window:e.xdestroywindow.window);
    }
}
