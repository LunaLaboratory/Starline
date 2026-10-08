// 所有権はコンパイル可能な拡張子識別子を持つ最小Cファイル。
// cgo の preamble は生成される複数の .c/.go の preamble に複製されるため、
// `register_host` の定義はここに置いて多重定義を回避する。

char *goHostCall(const char *module, const char *op, const char **argv, int argc);
void bang_set_host(void *f);

void register_host(void) {
    bang_set_host((void *)goHostCall);
}
