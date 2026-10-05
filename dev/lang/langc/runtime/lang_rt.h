/* Lang runtime (v0.1)。codegenが出す lang_print_* の実体。 */
#ifndef LANG_RT_H
#define LANG_RT_H

#include <stdint.h>

void lang_print_i64(int64_t v);
void lang_print_f64(double v);
void lang_print_bool(int v);
void lang_print_char(int32_t v);
void lang_print_str(const char *p, int64_t len);
/* 改行なしの生出力 (構造体表示用)。 */
void lang_print_raw(const char *p, int64_t len);
void lang_print_nl(void);
void lang_print_i64_raw(int64_t v);
void lang_print_f64_raw(double v);
void lang_print_bool_raw(int v);
void lang_print_char_raw(int32_t v);

#endif
