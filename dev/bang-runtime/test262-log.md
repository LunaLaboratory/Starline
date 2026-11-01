# Test262 実行ログ

- 実行日時: 2026/11/02/06:00
- 対象ディレクトリ: test/language/statements/block test/language/statements/break test/language/statements/continue test/language/statements/if test/language/statements/switch test/language/statements/while test/language/statements/try test/language/statements/for-of test/language/expressions/assignment
- 判定: negative はエラー期待 (phase近似)、それ以外は exit 0 期待
- harness: assert.js/sta.js のみ Rust組込みで代替、その他は skip
- skip: assert.throws 使用・module/async フラグ

| 結果 | 件数 |
|------|------|
- FAIL test/language/statements/break/S12.8_A7.js: bang error: 未定義のラベル: LABEL1
- FAIL test/language/statements/continue/S12.7_A7.js: bang error: 未定義のラベル: LABEL1
- FAIL test/language/statements/if/S12.5_A1.2_T1.js: bang error: 捕捉されなかった例外: Test262Error: #2: new false in expression is evaluated to true 
- FAIL test/language/statements/if/S12.5_A1.2_T2.js: bang error: 捕捉されなかった例外: Test262Error: #5.1: new false in expression is evaluated to true 
- FAIL(negative expected) test/language/statements/switch/scope-lex-async-function.js
- FAIL(negative expected) test/language/statements/switch/scope-lex-generator.js
- FAIL(negative expected) test/language/statements/switch/scope-lex-class.js
- FAIL(negative expected) test/language/statements/switch/scope-lex-async-generator.js
- FAIL test/language/statements/switch/S12.11_A1_T2.js: bang error: 捕捉されなかった例外: Test262Error: #3: SwitchTest(2) === 32. Actual:  SwitchTest(2) ===56
- FAIL test/language/statements/switch/scope-lex-close-case.js: bang error: assert.sameValue failed: inside !== outside ()
- FAIL test/language/statements/switch/scope-lex-close-dflt.js: bang error: assert.sameValue failed: inside !== outside ()
- FAIL(negative expected) test/language/statements/switch/scope-lex-const.js
- FAIL test/language/statements/switch/scope-lex-open-dflt.js: bang error: assert.sameValue failed: inside !== outside ()
- FAIL test/language/statements/switch/scope-lex-open-case.js: bang error: assert.sameValue failed: inside !== outside ()
- FAIL test/language/statements/switch/S12.11_A1_T4.js: bang error: 捕捉されなかった例外: ReferenceError: parseInt is not defined
- FAIL test/language/statements/while/S12.6.2_A7.js: bang error: 捕捉されなかった例外: Test262Error: #1: The "while" statement is evaluated as described in the Standard
- FAIL test/language/statements/while/S12.6.2_A4_T5.js: bang error: 捕捉されなかった例外: Test262Error: This code should be unreacheable
- FAIL test/language/statements/while/S12.6.2_A9.js: bang error: 捕捉されなかった例外: TypeError: Right-hand side of 'instanceof' is not callable
- FAIL test/language/statements/try/S12.14_A13_T2.js: bang error: 捕捉されなかった例外: Test262Error: #1.2: "finally" block must be evaluated
- FAIL test/language/statements/try/scope-catch-block-lex-open.js: bang error: assert.sameValue failed: inside !== outside ()
- FAIL test/language/statements/try/S12.14_A7_T1.js: bang error: 捕捉されなかった例外: ex1
- FAIL test/language/statements/try/S12.14_A7_T3.js: bang error: 捕捉されなかった例外: ex1
- FAIL test/language/statements/try/completion-values-fn-finally-return.js: bang error: assert.sameValue failed: try !== finally (1: try Return, catch Return, finally Return; Completion: finally)
- FAIL test/language/statements/try/S12.14_A7_T2.js: bang error: 捕捉されなかった例外: ex3
- FAIL test/language/statements/try/scope-catch-block-lex-close.js: bang error: SyntaxError: Identifier 'x' has already been declared
- FAIL test/language/statements/try/S12.14_A14.js: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 904, end: 936 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 909, end: 914 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "myObj" }), body: BlockStatement(BlockStatement { span: Span { start: 915, end: 936 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ThrowStatement(ThrowStatement { span: Span { start: 921, end: 932 }, node_id: Cell { value: NodeId(0) }, argument: StringLiteral(StringLiteral { span: Span { start: 927, end: 931 }, node_id: Cell { value: NodeId(0) }, lone_surrogates: false, value: "ex", raw: Some("\"ex\"") }) })]) }) })
- FAIL test/language/statements/try/dstr/ary-ptrn-elem-id-iter-val-array-prototype.js: bang error: assert.sameValue failed: 3 !== 42 ()
- FAIL test/language/statements/try/completion-values.js: bang error: assert.sameValue failed: undefined !== 42 ()
- FAIL test/language/statements/try/S12.14_A17.js: bang error: 捕捉されなかった例外: Test262Error: #1.2: Don`t must be exception
- FAIL test/language/statements/try/S12.14_A4.js: bang error: 捕捉されなかった例外: Test262Error: #1.2: Exception has DontDelete property
- FAIL test/language/statements/try/scope-catch-param-lex-open.js: bang error: assert.sameValue failed: inside !== outside ()
- FAIL test/language/statements/try/S12.14_A13_T3.js: bang error: 捕捉されなかった例外: Test262Error: #1.4: "finally" block must be evaluated
- FAIL test/language/statements/for-of/map-contract.js: bang error: 捕捉されなかった例外: ReferenceError: Map is not defined
- FAIL test/language/statements/for-of/array-contract.js: bang error: assert.sameValue failed: 1 !== 0 ()
- FAIL test/language/statements/for-of/map-expand-contract.js: bang error: 捕捉されなかった例外: ReferenceError: Map is not defined
- FAIL test/language/statements/for-of/iterator-next-result-done-attr.js: bang error: assert.sameValue failed: 1 !== 0 ()
- FAIL test/language/statements/for-of/uint8array.js: bang error: 捕捉されなかった例外: ReferenceError: Uint8Array is not defined
- FAIL test/language/statements/for-of/uint16array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Uint16Array is not defined
- FAIL test/language/statements/for-of/int8array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Int8Array is not defined
- FAIL test/language/statements/for-of/set-contract.js: bang error: 捕捉されなかった例外: ReferenceError: Set is not defined
- FAIL test/language/statements/for-of/uint8clampedarray.js: bang error: 捕捉されなかった例外: ReferenceError: Uint8ClampedArray is not defined
- FAIL test/language/statements/for-of/map-expand.js: bang error: 捕捉されなかった例外: ReferenceError: Map is not defined
- FAIL test/language/statements/for-of/continue-label-from-finally.js: bang error: 未定義のラベル: outer
- FAIL test/language/statements/for-of/float64array.js: bang error: 捕捉されなかった例外: ReferenceError: Float64Array is not defined
- FAIL test/language/statements/for-of/int32array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Int32Array is not defined
- FAIL test/language/statements/for-of/set-contract-expand.js: bang error: 捕捉されなかった例外: ReferenceError: Set is not defined
- FAIL test/language/statements/for-of/head-using-fresh-binding-per-iteration.js: bang error: 未対応の変数種別
- FAIL test/language/statements/for-of/uint16array.js: bang error: 捕捉されなかった例外: ReferenceError: Uint16Array is not defined
- FAIL test/language/statements/for-of/set-expand-contract.js: bang error: 捕捉されなかった例外: ReferenceError: Set is not defined
- FAIL test/language/statements/for-of/head-let-destructuring.js: bang error: assert.sameValue failed: number !== undefined (binding is block-scoped)
- FAIL test/language/statements/for-of/int8array.js: bang error: 捕捉されなかった例外: ReferenceError: Int8Array is not defined
- FAIL test/language/statements/for-of/cptn-decl-abrupt-empty.js: bang error: スタック不足
- FAIL test/language/statements/for-of/yield-from-catch.js: bang error: assert.sameValue failed: 1 !== 2 (Second iteration: pre-yield)
- FAIL test/language/statements/for-of/uint8clampedarray-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Uint8ClampedArray is not defined
- FAIL test/language/statements/for-of/uint32array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Uint32Array is not defined
- FAIL test/language/statements/for-of/cptn-expr-abrupt-empty.js: bang error: スタック不足
- FAIL test/language/statements/for-of/float32array.js: bang error: 捕捉されなかった例外: ReferenceError: Float32Array is not defined
- FAIL test/language/statements/for-of/arguments-unmapped-mutation.js: bang error: assert.sameValue failed: 2 !== 4 (argument at index 1)
- FAIL test/language/statements/for-of/int32array.js: bang error: 捕捉されなかった例外: ReferenceError: Int32Array is not defined
- FAIL test/language/statements/for-of/int16array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Int16Array is not defined
- FAIL test/language/statements/for-of/continue-from-catch.js: bang error: assert.sameValue failed: 1 !== 2 ()
- FAIL test/language/statements/for-of/Array.prototype.Symbol.iterator.js: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL test/language/statements/for-of/scope-body-lex-close.js: bang error: assert.sameValue failed: inside !== outside ()
- FAIL test/language/statements/for-of/set-expand.js: bang error: 捕捉されなかった例外: ReferenceError: Set is not defined
- FAIL test/language/statements/for-of/string-astral-truncated.js: bang error: assert.sameValue failed: � !== �d801 ()
- FAIL test/language/statements/for-of/head-var-bound-names-in-stmt.js: bang error: assert.sameValue failed: undefined !== 99 ()
- FAIL test/language/statements/for-of/Array.prototype.keys.js: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL test/language/statements/for-of/uint32array.js: bang error: 捕捉されなかった例外: ReferenceError: Uint32Array is not defined
- FAIL test/language/statements/for-of/dstr/var-ary-ptrn-elem-id-iter-val-array-prototype.js: bang error: assert.sameValue failed: 3 !== 42 ()
- FAIL test/language/statements/for-of/dstr/const-ary-ptrn-elem-id-iter-val-array-prototype.js: bang error: assert.sameValue failed: 3 !== 42 ()
- FAIL test/language/statements/for-of/dstr/obj-empty-symbol.js: bang error: 捕捉されなかった例外: TypeError: [object] is not a function
- FAIL test/language/statements/for-of/dstr/obj-rest-symbol-val.js: bang error: 捕捉されなかった例外: TypeError: [object] is not a function
- FAIL test/language/statements/for-of/dstr/obj-rest-str-val.js: bang error: assert.sameValue failed: undefined !== f ()
- FAIL test/language/statements/for-of/dstr/array-empty-iter-close.js: bang error: assert.sameValue failed: 0 !== 1 ()
- FAIL test/language/statements/for-of/dstr/let-ary-ptrn-elem-id-iter-val-array-prototype.js: bang error: assert.sameValue failed: 3 !== 42 ()
- FAIL test/language/statements/for-of/map.js: bang error: 捕捉されなかった例外: ReferenceError: Map is not defined
- FAIL test/language/statements/for-of/float64array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Float64Array is not defined
- FAIL test/language/statements/for-of/set.js: bang error: 捕捉されなかった例外: ReferenceError: Set is not defined
- FAIL test/language/statements/for-of/int16array.js: bang error: 捕捉されなかった例外: ReferenceError: Int16Array is not defined
- FAIL test/language/statements/for-of/uint8array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Uint8Array is not defined
- FAIL test/language/statements/for-of/Array.prototype.entries.js: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL test/language/statements/for-of/arguments-mapped-mutation.js: bang error: assert.sameValue failed: 2 !== 4 (argument at index 1)
- FAIL test/language/statements/for-of/map-contract-expand.js: bang error: 捕捉されなかった例外: ReferenceError: Map is not defined
- FAIL test/language/statements/for-of/break-label-from-finally.js: bang error: 未定義のラベル: outer
- FAIL test/language/statements/for-of/float32array-mutate.js: bang error: 捕捉されなかった例外: ReferenceError: Float32Array is not defined
- FAIL test/language/statements/for-of/array-expand.js: bang error: assert.sameValue failed: 1 !== 2 ()
- FAIL test/language/statements/for-of/yield-star-from-catch.js: bang error: assert.sameValue failed: 1 !== 2 (Third iteration: pre-yield)
- FAIL test/language/statements/for-of/iterator-as-proxy.js: bang error: 捕捉されなかった例外: ReferenceError: Proxy is not defined
- FAIL test/language/statements/for-of/arguments-mapped-aliasing.js: bang error: assert.sameValue failed: 2 !== 3 (argument at index 1)
- FAIL test/language/expressions/assignment/8.12.5-3-b_1.js: bang error: 列挙不可: Undefined
- FAIL test/language/expressions/assignment/S11.13.1_A5_T3.js: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 667, end: 748 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 673, end: 683 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "outerScope" }), body: BlockStatement(BlockStatement { span: Span { start: 685, end: 748 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([WithStatement(WithStatement { span: Span { start: 689, end: 746 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 695, end: 705 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "innerScope" }), body: BlockStatement(BlockStatement { span: Span { start: 707, end: 746 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 713, end: 742 }, node_id: Cell { value: NodeId(0) }, expression: AssignmentExpression(AssignmentExpression { span: Span { start: 713, end: 741 }, node_id: Cell { value: NodeId(0) }, operator: Assign, left: AssignmentTargetIdentifier(IdentifierReference { span: Span { start: 713, end: 714 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "x" }), right: ParenthesizedExpression(ParenthesizedExpression { span: Span { start: 717, end: 741 }, node_id: Cell { value: NodeId(0) }, expression: SequenceExpression(SequenceExpression { span: Span { start: 718, end: 740 }, node_id: Cell { value: NodeId(0) }, expressions: Vec([UnaryExpression(UnaryExpression { span: Span { start: 718, end: 737 }, node_id: Cell { value: NodeId(0) }, operator: Delete, argument: StaticMemberExpression(StaticMemberExpression { span: Span { start: 725, end: 737 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 725, end: 735 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "innerScope" }), property: IdentifierName { span: Span { start: 736, end: 737 }, node_id: Cell { value: NodeId(0) }, name: "x" } }) }), NumericLiteral(NumericLiteral { span: Span { start: 739, end: 740 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("2"), value: 2.0 })]) }) }) }) })]) }) })]) }) })
- FAIL test/language/expressions/assignment/11.13.1-4-1.js: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'value')
- FAIL test/language/expressions/assignment/S11.13.1_A6_T3.js: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 603, end: 647 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 609, end: 614 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "scope" }), body: BlockStatement(BlockStatement { span: Span { start: 616, end: 647 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 622, end: 643 }, node_id: Cell { value: NodeId(0) }, expression: AssignmentExpression(AssignmentExpression { span: Span { start: 622, end: 642 }, node_id: Cell { value: NodeId(0) }, operator: Assign, left: AssignmentTargetIdentifier(IdentifierReference { span: Span { start: 622, end: 623 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "x" }), right: ParenthesizedExpression(ParenthesizedExpression { span: Span { start: 626, end: 642 }, node_id: Cell { value: NodeId(0) }, expression: SequenceExpression(SequenceExpression { span: Span { start: 627, end: 641 }, node_id: Cell { value: NodeId(0) }, expressions: Vec([AssignmentExpression(AssignmentExpression { span: Span { start: 627, end: 638 }, node_id: Cell { value: NodeId(0) }, operator: Assign, left: StaticMemberExpression(StaticMemberExpression { span: Span { start: 627, end: 634 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 627, end: 632 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "scope" }), property: IdentifierName { span: Span { start: 633, end: 634 }, node_id: Cell { value: NodeId(0) }, name: "x" } }), right: NumericLiteral(NumericLiteral { span: Span { start: 637, end: 638 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("2"), value: 2.0 }) }), NumericLiteral(NumericLiteral { span: Span { start: 640, end: 641 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("1"), value: 1.0 })]) }) }) }) })]) }) })
- FAIL test/language/expressions/assignment/S11.13.1_A5_T2.js: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 648, end: 691 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 654, end: 659 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "scope" }), body: BlockStatement(BlockStatement { span: Span { start: 661, end: 691 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 665, end: 689 }, node_id: Cell { value: NodeId(0) }, expression: AssignmentExpression(AssignmentExpression { span: Span { start: 665, end: 688 }, node_id: Cell { value: NodeId(0) }, operator: Assign, left: AssignmentTargetIdentifier(IdentifierReference { span: Span { start: 665, end: 666 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "x" }), right: ParenthesizedExpression(ParenthesizedExpression { span: Span { start: 669, end: 688 }, node_id: Cell { value: NodeId(0) }, expression: SequenceExpression(SequenceExpression { span: Span { start: 670, end: 687 }, node_id: Cell { value: NodeId(0) }, expressions: Vec([UnaryExpression(UnaryExpression { span: Span { start: 670, end: 684 }, node_id: Cell { value: NodeId(0) }, operator: Delete, argument: StaticMemberExpression(StaticMemberExpression { span: Span { start: 677, end: 684 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 677, end: 682 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "scope" }), property: IdentifierName { span: Span { start: 683, end: 684 }, node_id: Cell { value: NodeId(0) }, name: "x" } }) }), NumericLiteral(NumericLiteral { span: Span { start: 686, end: 687 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("2"), value: 2.0 })]) }) }) }) })]) }) })
- FAIL test/language/expressions/assignment/S11.13.1_A5_T1.js: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 682, end: 729 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 688, end: 693 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "scope" }), body: BlockStatement(BlockStatement { span: Span { start: 695, end: 729 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 701, end: 725 }, node_id: Cell { value: NodeId(0) }, expression: AssignmentExpression(AssignmentExpression { span: Span { start: 701, end: 724 }, node_id: Cell { value: NodeId(0) }, operator: Assign, left: AssignmentTargetIdentifier(IdentifierReference { span: Span { start: 701, end: 702 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "x" }), right: ParenthesizedExpression(ParenthesizedExpression { span: Span { start: 705, end: 724 }, node_id: Cell { value: NodeId(0) }, expression: SequenceExpression(SequenceExpression { span: Span { start: 706, end: 723 }, node_id: Cell { value: NodeId(0) }, expressions: Vec([UnaryExpression(UnaryExpression { span: Span { start: 706, end: 720 }, node_id: Cell { value: NodeId(0) }, operator: Delete, argument: StaticMemberExpression(StaticMemberExpression { span: Span { start: 713, end: 720 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 713, end: 718 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "scope" }), property: IdentifierName { span: Span { start: 719, end: 720 }, node_id: Cell { value: NodeId(0) }, name: "x" } }) }), NumericLiteral(NumericLiteral { span: Span { start: 722, end: 723 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("2"), value: 2.0 })]) }) }) }) })]) }) })
- FAIL test/language/expressions/assignment/S11.13.1_A6_T2.js: bang error: 捕捉されなかった例外: Test262Error: #1: innerX === 2. Actual: 1
- FAIL test/language/expressions/assignment/S11.13.1_A6_T1.js: bang error: 捕捉されなかった例外: Test262Error: #1: innerX === undefined. Actual: 1
- FAIL test/language/expressions/assignment/S8.12.4_A1.js: bang error: 捕捉されなかった例外: Test262Error: #1: __e = Math.E; Math.E = 1; Math.E === __e. Actual: 1
- FAIL test/language/expressions/assignment/dstr/obj-empty-symbol.js: bang error: 捕捉されなかった例外: TypeError: [object] is not a function
- FAIL test/language/expressions/assignment/dstr/obj-rest-symbol-val.js: bang error: 捕捉されなかった例外: TypeError: [object] is not a function
- FAIL test/language/expressions/assignment/dstr/obj-rest-str-val.js: bang error: assert.sameValue failed: undefined !== f ()
- FAIL test/language/expressions/assignment/dstr/array-empty-iter-close.js: bang error: assert.sameValue failed: 0 !== 1 ()
- FAIL test/language/expressions/assignment/8.14.4-8-b_1.js: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
| pass | 1132 |
| fail | 103 |
| skip | 485 (throws=380 harness=103 flag=2) |

## 失敗詳細

（上の失敗行を参照）
