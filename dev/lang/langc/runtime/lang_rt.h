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

/* par: 並列化可能領域の実行。実装はスレッドプール (pthread)。
 * body は (反復値, 文脈) を受け取る関数ポインタ。
 * 安全側固定 (SPEC §6): コストモデルで逐次実行を選ぶことがある。 */
typedef void (*lang_par_fn)(int32_t value, void *ctx);

/* [lo, hi) を並列実行する。作業量が小さい場合は逐次実行にフォールバック。 */
void lang_par_for(int32_t lo, int32_t hi, lang_par_fn body, void *ctx);

/* 逐次実行を強制する場合 (コストモデルで逐次を選ぶときの内部用)。 */
void lang_par_for_seq(int32_t lo, int32_t hi, lang_par_fn body, void *ctx);

#endif
