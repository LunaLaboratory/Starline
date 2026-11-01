# Completion and Environment Unwind Design

## 1. Completion Types

ECMAScript defines 5 completion types:
- Normal
- Break
- Continue
- Return
- Throw

Each completion carries a value and a target (for break/continue labels).

## 2. Environment Unwind Rules

| Completion | CreateIterationEnv? | Update runs? | Env restoration |
|------------|-------------------|--------------|-----------------|
| Normal (test false) | No | No | frame.env → loop outer env |
| Normal (body completes) | Yes (before update) | Yes (new env) | New env stays current |
| Continue | Yes (before update) | Yes (new env) | New env stays current |
| Break | No | No | frame.env → loop outer env (via ExitBlock for nested blocks) |
| Return | No | No | Frame popped (env goes with frame) |
| Throw | No | No | Handler restores frame.env to try-entry env |

## 3. Nested Block Exit

Nested `Stmt::Block { scoped: true }` emits EnterBlock/ExitBlock. Break/continue/return/throw inside a block must emit ExitBlock for each enclosing block before the jump.

The compiler tracks `loop_ctx.blocks` (count of active block scopes including per-iteration envs). Break/continue/return emit `ExitBlock` × `loop_ctx.blocks` before the jump.

## 4. Labeled Break/Continue

Labeled break/continue must:
1. Exit all nested blocks (ExitBlock × blocks)
2. Exit per-iteration envs (if any)
3. Jump to the labeled loop's target
4. For labeled continue: the target loop's per-iteration env must be correctly set up

The `compile_labeled_jump` function must emit ExitBlock for all active blocks, including per-iteration envs.

## 5. Try/Catch/Finally Integration

- Try entry: record `handler.env` = current frame.env.
- On catch: restore frame.env = handler.env before running catch body.
- On finally: restore frame.env = handler.env before running finally body.
- Abrupt completion in finally: propagate (Completion replacement rules).
- Exception unwinding: if no handler, frame is popped (env goes with frame).

## 6. Generator Integration

- Yield: clone Frame (env + parents + loop_contexts) into GeneratorState.
- Resume: restore Frame (env + parents + loop_contexts).
- Return/Throw on generator: abrupt resume runs finally blocks; env restoration via ExitBlock.

## 7. Completion Value Propagation

- Normal completion: iterationResult = last body value (or undefined).
- Break: iterationResult = undefined (break completes the loop).
- Continue: iterationResult = undefined (continue is not a completion value).
- Return: function returns with the return value.
- Throw: exception propagates.

## 8. Environment Restoration on Abrupt Completion

For each abrupt completion type:
- **Break**: PopLoopEnv (restore to loop outer env) + ExitBlock for nested blocks.
- **Continue**: No restoration (per-iteration env stays current for update).
- **Return**: Frame popped (no restoration needed).
- **Throw**: Handler restores frame.env to try-entry env (or frame popped if uncaught).
'''
open(p, "w", encoding="utf-8").write(s)
print("done")