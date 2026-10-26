# yomogi memory

Phase 6C design-only. Key decisions:
- Common ClassElement representation: ClassElement enum (Method { kind: MethodKind { Ordinary, Constructor } }, Accessor { kind: AccessorKind { Get, Set } }), is_static, key, computed, function.
- Placement: instance → C.prototype; static → C.
- HomeObject: store in FuncData as Option<u32> home_object (heap index of the object whose prototype is the home prototype). Decided to add field to FuncData (requires updating MakeFunction sites and GC mark). Alternative parallel map noted as fallback.
- Computed key evaluation order: spec order — evaluate key expression first, then the method value function expression? Actually class body evaluation: for each element, evaluate key, then value. Document.
- Accessor integration with existing Accessor machinery (Option A Property enum).
- Not in scope: super(), super.foo, fields, static blocks (already in Expr::Class but not lowered), private.
