/* Lang runtime (v0.1)。codegenが出す lang_print_* の実体。 */
#include "lang_rt.h"
#include <stdio.h>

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
