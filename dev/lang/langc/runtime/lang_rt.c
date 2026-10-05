/* Lang runtime (v0.1)。codegenが出す lang_print_* の実体。 */
#include "lang_rt.h"
#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

void lang_print_i64(int64_t v) {
    printf("%lld\n", (long long)v);
}

void lang_print_f64(double v) {
    printf("%g\n", v);
}

void lang_print_bool(int v) {
    printf("%s\n", v ? "true" : "false");
}

void lang_print_char(int32_t v) {
    unsigned char buf[4];
    int n = 0;
    if (v < 0 || v > 0x10FFFF) {
        v = 0xFFFD;
    }
    if (v < 0x80) {
        buf[n++] = (unsigned char)v;
    } else if (v < 0x800) {
        buf[n++] = (unsigned char)(0xC0 | (v >> 6));
        buf[n++] = (unsigned char)(0x80 | (v & 0x3F));
    } else if (v < 0x10000) {
        buf[n++] = (unsigned char)(0xE0 | (v >> 12));
        buf[n++] = (unsigned char)(0x80 | ((v >> 6) & 0x3F));
        buf[n++] = (unsigned char)(0x80 | (v & 0x3F));
    } else {
        buf[n++] = (unsigned char)(0xF0 | (v >> 18));
        buf[n++] = (unsigned char)(0x80 | ((v >> 12) & 0x3F));
        buf[n++] = (unsigned char)(0x80 | ((v >> 6) & 0x3F));
        buf[n++] = (unsigned char)(0x80 | (v & 0x3F));
    }
    fwrite(buf, 1, (size_t)n, stdout);
    putchar('\n');
}

void lang_print_str(const char *p, int64_t len) {
    if (len > 0 && p != 0) {
        fwrite(p, 1, (size_t)len, stdout);
    }
    putchar('\n');
}

void lang_print_raw(const char *p, int64_t len) {
    if (len > 0 && p != 0) {
        fwrite(p, 1, (size_t)len, stdout);
    }
}

void lang_print_nl(void) {
    putchar('\n');
}

void lang_print_i64_raw(int64_t v) {
    printf("%lld", (long long)v);
}

void lang_print_f64_raw(double v) {
    printf("%g", v);
}

void lang_print_bool_raw(int v) {
    printf("%s", v ? "true" : "false");
}

static void print_utf8_raw(int32_t v) {
    unsigned char buf[4];
    int n = 0;
    if (v < 0 || v > 0x10FFFF) {
        v = 0xFFFD;
    }
    if (v < 0x80) {
        buf[n++] = (unsigned char)v;
    } else if (v < 0x800) {
        buf[n++] = (unsigned char)(0xC0 | (v >> 6));
        buf[n++] = (unsigned char)(0x80 | (v & 0x3F));
    } else if (v < 0x10000) {
        buf[n++] = (unsigned char)(0xE0 | (v >> 12));
        buf[n++] = (unsigned char)(0x80 | ((v >> 6) & 0x3F));
        buf[n++] = (unsigned char)(0x80 | (v & 0x3F));
    } else {
        buf[n++] = (unsigned char)(0xF0 | (v >> 18));
        buf[n++] = (unsigned char)(0x80 | ((v >> 12) & 0x3F));
        buf[n++] = (unsigned char)(0x80 | ((v >> 6) & 0x3F));
        buf[n++] = (unsigned char)(0x80 | (v & 0x3F));
    }
    fwrite(buf, 1, (size_t)n, stdout);
}

void lang_print_char_raw(int32_t v) {
    print_utf8_raw(v);
}

/* ---- par: スレッドプール (pthread) ----
 * 方針 (SPEC 6節 / PLAN 10節): par は「この領域は並列実行可能である」の宣言。
 * 安全性はコンパイラの borrow checker が担保し、runtime は実行のみ擔う。
 * コストモデル: 反復数が閾値未満なら逐次実行にフォールバックする。
 * pthread はユーザーには見せず、Lang の抽象 par の下に隠す。 */

#define LANG_POOL_MAX 32
/* これ未満の反復数は逐次実行にフォールバックする。 */
#define LANG_PAR_MIN_ITERS 256

typedef struct {
    int32_t lo;
    int32_t hi;
    lang_par_fn body;
    void *ctx;
    atomic_int next;
} par_job;

/* ワーカーは次の反復値を原子的に取り出して処理する。 */
static void *par_worker(void *arg) {
    par_job *job = (par_job *)arg;
    for (;;) {
        int32_t i = atomic_fetch_add(&job->next, 1);
        if (i >= job->hi) {
            break;
        }
        job->body(i, job->ctx);
    }
    return NULL;
}

void lang_par_for_seq(int32_t lo, int32_t hi, lang_par_fn body, void *ctx) {
    for (int32_t i = lo; i < hi; i++) {
        body(i, ctx);
    }
}

void lang_par_for(int32_t lo, int32_t hi, lang_par_fn body, void *ctx) {
    int32_t n = hi - lo;
    if (n <= 0) {
        return;
    }
    /* コストモデル: 作業量が小さい場合はスレッドのオーバーヘッドが勝つ。 */
    if (n < LANG_PAR_MIN_ITERS) {
        lang_par_for_seq(lo, hi, body, ctx);
        return;
    }
    par_job job;
    job.lo = lo;
    job.hi = hi;
    job.body = body;
    job.ctx = ctx;
    atomic_init(&job.next, lo);

    long online = sysconf(_SC_NPROCESSORS_ONLN);
    int nthreads = (online > 0) ? (int)online : 1;
    if (nthreads > LANG_POOL_MAX) {
        nthreads = LANG_POOL_MAX;
    }
    /* 1反復あたり1スレッドは無駄なので反復数で頭打ちにする。 */
    if (nthreads > n / LANG_PAR_MIN_ITERS + 1) {
        nthreads = n / LANG_PAR_MIN_ITERS + 1;
    }
    if (nthreads <= 1) {
        lang_par_for_seq(lo, hi, body, ctx);
        return;
    }

    pthread_t th[LANG_POOL_MAX];
    int started = 0;
    for (int t = 0; t < nthreads; t++) {
        if (pthread_create(&th[started], NULL, par_worker, &job) != 0) {
            break; /* 枯渇時は起動分だけ並列、残りは逐次。 */
        }
        started++;
    }
    /* メインスレッドも作業者になる。 */
    par_worker(&job);
    for (int t = 0; t < started; t++) {
        pthread_join(th[t], NULL);
    }
    if (started == 0) {
        lang_par_for_seq(lo, hi, body, ctx);
    }
}
