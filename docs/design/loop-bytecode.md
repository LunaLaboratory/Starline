# Loop Bytecode Architecture

## 1. LoopContext Structure

```rust
struct LoopContext {
    outer_env: EnvRef,           // loop outer environment
    loop_env: Option<EnvRef>,    // lexical loop environment (for let/const)
    break_target: usize,         // jump target for break
    continue_target: usize,      // jump target for continue
    block_depth: usize,          // number of active block envs (including per-iteration)
}
```

This is a compiler-side structure. At runtime, the VM uses `Frame.loop_contexts: Vec<LoopContext>` (a stack of outer envs) and `Frame.env` for the current env.

## 2. Opcodes

### Environment Management
- `PushLoopEnv`: push current frame.env onto loop_contexts stack
- `PopLoopEnv`: pop from loop_contexts, restore frame.env to outer_env
- `EnterBlock`: create new child env (parent = current env), set frame.env
- `ExitBlock`: restore frame.env to parent
- `CreateIterationEnv { names }`: create new per-iteration env (parent = loop outer env from loop_contexts), copy bindings
- `DeclareLexical { name, is_const }`: create Uninitialized binding in current env
- `InitializeBinding(name)`: set binding to Initialized(value), pop value from stack
- `LoadVar(name)`: read binding (TDZ check)
- `StoreVar(name)`: set mutable binding (TDZ + const check)

### Control Flow
- `Jump(target)`: unconditional jump
- `JumpIfFalse(target)`: conditional jump
- `Break` / `Continue`: handled by compiler (emit ExitBlock + Jump)

## 3. Opcode Responsibilities

| Opcode | Responsibility |
|--------|---------------|
| PushLoopEnv | Save current env as loop outer env |
| PopLoopEnv | Restore frame.env to loop outer env |
| EnterBlock | Create child env (block scope) |
| ExitBlock | Restore parent env |
| CreateIterationEnv | Create per-iteration env (parent = loop outer, copy bindings) |
| DeclareLexical | Create Uninitialized binding |
| InitializeBinding | Set binding to Initialized(value) |
| LoadVar | Read binding (TDZ check) |
| StoreVar | Set mutable binding (TDZ + const check) |

## 4. Control Flow and Environment Unwinding

### Break
1. Emit ExitBlock × block_depth (nested blocks + per-iteration env)
2. Jump to break_target

### Continue
1. Emit ExitBlock × block_depth (nested blocks only, NOT per-iteration env)
2. Jump to continue_target (update expression)
3. CreateIterationEnv (new per-iteration env)
4. Jump to loop test

### Return
1. Emit ExitBlock × block_depth
2. PopLoopEnv (restore to loop outer env)
3. Op::Return

### Throw
1. Propagate exception (handler dispatch)
2. Handler restores frame.env to try-entry env
3. If no handler, frame popped (env goes with frame)

## 5. Nested Loop Handling

Each loop has its own LoopContext. Inner loops push/pop their own loop_contexts entries. The `block_depth` tracks only the blocks entered within this loop's body (including per-iteration envs).

When a labeled break targets an outer loop:
- ExitBlock × (inner blocks + inner loop envs)
- PopLoopEnv for inner loop
- Jump to outer loop's break target
- PopLoopEnv for outer loop (if exiting)

## 6. Generator Integration

- Yield: clone Frame (env + parents + loop_contexts) into GeneratorState
- Resume: restore Frame (env + parents + loop_contexts)
- Per-iteration env is preserved across yield/resume via Frame clone

## 7. GC Integration

- mark_env: walk Environment.parent chain, mark all Initialized values
- Frame envs, generator frame envs, globals: all use mark_env
- Closure-captured envs: mark_env via Cell::Func handler
- Per-iteration envs retained by closures: marked via closure's captured env
'''
open(p, "w", encoding="utf-8").write(s)
print("done")