# Rust / Go JS/TS Runtime Architecture

## 1. 結論

JS/TSランタイムは、RustとGoを同じ責務の中で競合させず、明確に二層へ分離する。

```text
                    JS / TS Runtime
                          │
                 ┌────────┴────────┐
                 │                 │
              Rust               Go
           Engine / Core       Host / System
                 │                 │
       ┌─────────┼─────────┐   ┌───┼──────────┐
       │         │         │   │   │          │
     Parser   Compiler     VM  OS  Network   I/O
       │         │         │   │   │          │
       └─────────┼─────────┘   └───┼──────────┘
                 │                 │
                 └──── Host ABI ───┘
```

原則として、

- **Rust = JS/TSを理解し、コンパイルし、実行するエンジン**
- **Go = エンジンにOS・ネットワーク・外部リソースを提供するHost/System層**

とする。

RustとGoの役割を曖昧にしないことを最重要方針とする。

---

## 2. Rust Engine / Core

RustはJS/TSランタイムそのものを担当する。

### 担当範囲

```text
Rust
├── JavaScript Parser
├── TypeScript Parser
├── AST
├── Scope
├── Resolver
├── Type System
├── Compiler
├── Bytecode
├── VM
├── Garbage Collector
├── JavaScript Object Model
├── Function / Closure
├── Promise
├── Microtask
├── Module System
├── Built-in Objects
└── JS Runtime Core
```

Rust側は「JS/TSという言語を実行するために必要な状態」を所有する。

例えば以下はRustの管理対象とする。

```text
JSValue
JSObject
JSFunction
JSArray
Promise
Closure
Scope
Module
Bytecode
VM State
GC Heap
```

これらをGo側に直接公開しない。

---

## 3. Go Host / System

GoはRust Engineの外側に存在するHost/System層として扱う。

### 担当範囲

```text
Go
├── CLI
├── HTTP
├── TCP / UDP
├── DNS
├── TLS
├── Filesystem
├── Process
├── OS Integration
├── Signals
├── Logging
├── Metrics
├── Runtime Management
└── Worker Management
```

GoはJS VMの内部状態を直接操作しない。

例えば、

```text
JSObject
JSFunction
Promise
GC Heap
VM Stack
```

などはGoから直接触らない。

---

## 4. Host ABI

RustとGoの境界にはHost ABIを設ける。

```text
                 Rust Engine
                     │
                     │ Host ABI
                     ▼
                  Go Host
                     │
        ┌────────────┼────────────┐
        ▼            ▼            ▼
     Network       Filesystem    Process
```

Rust側から見ると、

```text
host.call(
    module,
    operation,
    arguments
)
```

のような抽象インターフェースとして扱う。

Go側は、その要求を実際のOS機能へ変換する。

---

## 5. JS APIとHostの関係

JS APIそのものをGoに実装するのではなく、JS APIはRust側に存在させる。

例えば `fetch()` の場合、

```text
JavaScript
    │
    ▼
fetch()
    │
    ▼
Rust Runtime
    │
    │ Host ABI
    ▼
Go Network Host
    │
    ▼
Network
```

となる。

同様に、

```text
readFile()
    ↓
Rust JS API
    ↓
Host ABI
    ↓
Go Filesystem
```

とする。

これにより、JS APIとOS実装を分離できる。

---

## 6. RustとGoの境界ルール

### RustからGoへ渡してよいもの

```text
Primitive values
String
Byte buffer
Handle
Resource ID
Request ID
Error
Structured data
```

### Goへ直接渡してはいけないもの

```text
JSObject
JSFunction
Promise object
GC object
VM internal pointer
VM stack pointer
Rust internal AST
Rust internal compiler state
```

特にGC管理下のオブジェクトをGoへ直接渡さない。

必要な場合はHandle方式を使用する。

```text
Rust
┌───────────────────┐
│ JSObject           │
│ 0x12345678         │
└─────────┬─────────┘
          │
          │ Handle: 42
          ▼
Go
┌───────────────────┐
│ Resource / Handle │
│ 42                │
└───────────────────┘
```

これによりRust側のメモリ管理を維持できる。

---

## 7. 初期実装

初期段階では、RustとGoを同一プロセス内で接続する。

```text
┌──────────────────────────────┐
│          Runtime             │
│                              │
│  ┌────────────────────────┐  │
│  │      Rust Engine       │  │
│  │                        │  │
│  │ Parser / Compiler / VM │  │
│  └───────────┬────────────┘  │
│              │ FFI / ABI      │
│  ┌───────────▼────────────┐  │
│  │       Go Host          │  │
│  │                        │  │
│  │ Network / FS / Process │  │
│  └────────────────────────┘  │
└──────────────────────────────┘
```

RustとGoの接続方法はFFI等を使用する。

ただし、内部設計ではHost ABIを独立した抽象層として定義する。

---

## 8. 将来的な分離

Host ABIを維持すれば、Go Hostを別実装へ交換できる。

```text
                    Rust Engine
                         │
                    Host ABI
                         │
          ┌──────────────┴──────────────┐
          │                             │
       Go Host                     Comet Host
          │                             │
   Linux / Windows                  CometOS
```

これにより、将来的にCometOSへ移植する場合も、Rust Engineそのものを大きく変更せずに済む。

---

## 9. IPC / Shared Memoryへの拡張

初期段階では同一プロセス + FFIを使用する。

将来的に必要となった場合、

```text
Go Host
   │
   │ IPC
   │
Rust Engine
```

または、

```text
Go Host
   │
   │ Shared Memory
   │
Rust Engine
```

へ移行できる設計とする。

ただし、Host ABIを維持することで、通信方式の変更をランタイム内部の設計変更にしない。

---

## 10. 最終的な構造

```text
                    JavaScript / TypeScript
                              │
                              ▼
                    ┌───────────────────┐
                    │    Rust Engine    │
                    │                   │
                    │ Parser            │
                    │ AST               │
                    │ Resolver          │
                    │ Type System       │
                    │ Compiler          │
                    │ Bytecode          │
                    │ VM                │
                    │ GC                │
                    │ Object Model      │
                    │ Promise           │
                    │ Module System     │
                    └─────────┬─────────┘
                              │
                         Host ABI
                              │
                    ┌─────────┴─────────┐
                    │                   │
             ┌──────▼──────┐     ┌──────▼──────┐
             │   Go Host   │     │ Comet Host  │
             │             │     │             │
             │ Network     │     │ CometOS     │
             │ Filesystem  │     │ Native APIs │
             │ Process     │     │             │
             │ OS          │     │             │
             └─────────────┘     └─────────────┘
```

## 11. 設計原則

1. RustはJS/TSエンジンに集中する。
2. GoはHost/System層に集中する。
3. GoからRust VM内部へ直接アクセスしない。
4. RustのGC管理オブジェクトをGoへ直接渡さない。
5. RustとGoの境界にはHost ABIを設ける。
6. JS APIはRust側に実装し、必要に応じてHost ABIを呼び出す。
7. 初期実装は同一プロセス + FFIを基本とする。
8. Host ABIを維持し、将来IPC/shared memoryへ移行可能にする。
9. Go HostをCometOS向けHostへ置換できる構造にする。
10. Rust EngineとHost Systemを独立したコンポーネントとして設計する。

## 12. 最終判断

このランタイムでは、

```text
Rust = Runtime Engine
Go   = Runtime Host
```

とする。

RustとGoを「機能ごとに半々に分ける」のではなく、**言語処理・実行と、外部世界へのアクセスという境界で分ける**。

この境界をHost ABIとして固定することで、Linux/Windows上ではGo Host、将来的にはCometOS Hostという複数の実行環境を同じRust Engine上に構築できる。