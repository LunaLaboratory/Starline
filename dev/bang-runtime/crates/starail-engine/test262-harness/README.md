# Vendored Test262 harness helpers (v2 candidate)

Source: `D:/test262` (`/mnt/d/test262`), commit
`2a1ade303f72d3de80565c921d685222405c32ce`.

These files are copied byte-for-byte from `harness/` and retained for
reproducible enablement. Ten of the twelve are embedded with `include_str!` by
`src/test262_harness.rs`; they are test assertions/data, not engine
implementations. The upstream BSD license is retained in `LICENSE`.

`decimalToHexString.js` (uses `>>>=`, which hits an unhandled `UShr` arm in the
engine's `apply_bin`) and `nativeFunctionMatcher.js` (requires
`[native code]` function source text) are vendored but **not enabled**: embedding
them would turn skips into runner-attributable failures. They stay explicit
blockers until the engine gains those features.

| File | SHA-256 |
|---|---|
| `decimalToHexString.js` | `e49d91471f7f783bafd191cba160c24bac9f1d26ec66bb0dcea21d233ba90738` |
| `fnGlobalObject.js` | `b26c5b0e821e8c24dfe9d8aec5ce07c1baca9dd3c8ccef8b00989858ed8be08e` |
| `nans.js` | `6e65792fb25e7e3afcae477b7840c7a2894ff64577f46281695d4c0c325b9912` |
| `compareIterator.js` | `6a0197e5244b00b2433d5c4a42bc52569630e09b39741231f0f82f16841aa667` |
| `nativeErrors.js` | `aeca17e9d25fc82b5db6483ff977f23876d991af0c0a0a286202eb539fc56d97` |
| `testAtomics.js` | `69c936e6d5dd4fbe11f6ca0e8a8faec156f741f258f93f0a006d97e8d2d59c71` |
| `proxyTrapsHelper.js` | `0bf60b6bbfa5b482cf5116d90dfb9136cd8c8446bf3196a9234d0a8aea099b3f` |
| `regExpUtils.js` | `96c865691cba56c283e04f5c4c396f691f1fbc93baafda87dc1653c78229e180` |
| `nativeFunctionMatcher.js` | `3f313d60b0a9345d7a8bd692285bab4320fd3572adf36c151b71c531594140e8` |
| `deepEqual.js` | `4764a0cf04e8e12e4c78bf10552ce7beab2647829bc4b9bb518e77f1446c89d6` |
| `testTypedArray.js` | `6e158473b9214d3e8cc40defca13e6d911604c4bfe2340f2afcf43fcc0aa03f6` |
| `byteConversionValues.js` | `30c5e367c9ee0e3811b09bb12e2f78f73f185ea9bb7954c9d0abec0842ffd023` |
| `LICENSE` | `412125aedd905ca893eeb4866511fe767086a80552c629d550b85bb927e2383f` |

`isConstructor.js` remains the existing compact equivalent in
`test262_harness.rs`. `asyncHelpers.js`, `atomicsHelper.js`, Temporal helpers,
and shell helpers remain unsupported because they require host/agent features
or proposal semantics this runner does not provide.
