#include <stdint.h>
#include <stdio.h>

#if !defined(__x86_64__) || !defined(__GNUC__)
#error This probe requires GCC-compatible attributes on x86-64.
#endif
#define MS __attribute__((ms_abi, noinline, noclone))
#define SYSV __attribute__((sysv_abi, noinline, noclone))

typedef struct { uint64_t lo, hi; } pair_t;
typedef uint64_t (__attribute__((ms_abi)) *ms_callback_t)(uint64_t, uint64_t);
static volatile uint64_t inputs[] = {1,2,3,4,5,6};

static MS uint64_t ms_six(uint64_t a, uint64_t b, uint64_t c, uint64_t d, uint64_t e, uint64_t f) {
    return a+2*b+3*c+4*d+5*e+6*f;
}
static SYSV uint64_t sysv_six(uint64_t a, uint64_t b, uint64_t c, uint64_t d, uint64_t e, uint64_t f) {
    return a+2*b+3*c+4*d+5*e+6*f;
}
static MS uint64_t ms_to_sysv(uint64_t a, uint64_t b, uint64_t c, uint64_t d, uint64_t e, uint64_t f) {
    return sysv_six(a,b,c,d,e,f);
}
static MS double ms_mixed(uint64_t a, double b, uint64_t c, double d, double e) {
    return (double)a + 2*b + (double)(3*c) + 4*d + 5*e;
}
static MS uint64_t ms_callback(uint64_t a, uint64_t b) { return 10*a+b; }
static SYSV uint64_t sysv_invoke(ms_callback_t fn, uint64_t a, uint64_t b) { return fn(a,b); }
static MS pair_t ms_pair(uint64_t a, uint64_t b) { return (pair_t){a+100,b+200}; }

static int check(const char *name, int pass) {
    printf("%s %s\n", pass?"PASS":"FAIL",name);
    return !pass;
}
int main(void) {
    int fails=0;
    uint64_t a=inputs[0], b=inputs[1], c=inputs[2], d=inputs[3], e=inputs[4], f=inputs[5];
    fails += check("ABI01 SysV -> MS six integers",ms_six(a,b,c,d,e,f)==91);
    fails += check("ABI02 MS -> SysV six integers",ms_to_sysv(a,b,c,d,e,f)==91);
    fails += check("ABI03 MS mixed FP/integer",ms_mixed(a,(double)b,c,(double)d,(double)e)==55.0);
    fails += check("ABI04 MS typed callback",sysv_invoke(ms_callback,a,b)==12);
    pair_t x=ms_pair(a,b);
    fails += check("ABI05 MS aggregate return",x.lo==101 && x.hi==202);
    printf("%d/5 PASS\n",5-fails);
    return fails ? 1:0;
}
