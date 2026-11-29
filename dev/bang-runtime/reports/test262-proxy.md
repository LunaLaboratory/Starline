# Test262 Report: Proxy

- date: 2026/11/29/18:51
- engine: starail-engine (`/home/nekomakura/starail-t262/bang-runtime/crates/starail-engine/target/debug/examples/run_file`)
- test262: `/home/nekomakura/test262`
- dirs: test/built-ins/Proxy
- timeout per file: 10s
- policy: negative = error expected (phase approx); harness assert.js/sta.js builtin; skip assert.throws / module / async

| result | count |
|--------|-------|
| pass | 71 |
| fail | 56 |
| skip | 184 (throws=150 harness=33 flag=1) |

## failure detail

- FAIL `test/built-ins/Proxy/defineProperty/desc-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/resultdesc-return-not-configurable.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/resultdesc-return-configurable.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/get-fn-realm-recursive.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/getPrototypeOf/not-extensible-same-proto.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/getPrototypeOf/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/getPrototypeOf/instanceof-custom-return-accepted.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/getPrototypeOf/trap-is-undefined-target-is-proxy.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/built-ins/Proxy/getPrototypeOf/trap-is-undefined.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/revocable/target-is-revoked-function-proxy.js`: bang error: assert.sameValue failed: object !== function ()
- FAIL `test/built-ins/Proxy/revocable/revocation-function-property-order.js`: bang error: assert failed: The `length` property comes before the `name` property on built-in functions
- FAIL `test/built-ins/Proxy/revocable/builtin.js`: bang error: assert failed: Object.isExtensible(Proxy.revocable) must return true
- FAIL `test/built-ins/Proxy/revocable/revocation-function-extensible.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/revocable/revocation-function-prototype.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/built-ins/Proxy/construct/trap-is-undefined-proto-from-cross-realm-newtarget.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/construct/trap-is-undefined-no-property.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/construct/trap-is-null-target-is-proxy.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/construct/call-parameters-new-target.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/construct/trap-is-undefined-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/construct/trap-is-undefined.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/construct/trap-is-null.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/construct/trap-is-undefined-proto-from-newtarget-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/construct/arguments-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/has/call-object-create.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/has/trap-is-missing-target-is-proxy.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/has/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/has/return-false-target-prop-exists-using-with.js`: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 546, end: 586 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 551, end: 552 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "p" }), body: BlockStatement(BlockStatement { span: Span { start: 554, end: 586 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 558, end: 584 }, node_id: Cell { value: NodeId(0) }, expression: CallExpression(CallExpression { span: Span { start: 558, end: 583 }, node_id: Cell { value: NodeId(0) }, optional: false, pure: false, callee: StaticMemberExpression(StaticMemberExpression { span: Span { start: 558, end: 574 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 558, end: 564 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "assert" }), property: IdentifierName { span: Span { start: 565, end: 574 }, node_id: Cell { value: NodeId(0) }, name: "sameValue" } }), type_arguments: None, arguments: Vec([Identifier(IdentifierReference { span: Span { start: 575, end: 579 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "attr" }), NumericLiteral(NumericLiteral { span: Span { start: 581, end: 582 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("0"), value: 0.0 })]) }) })]) }) })
- FAIL `test/built-ins/Proxy/has/return-true-target-prop-exists-using-with.js`: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 504, end: 544 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 509, end: 510 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "p" }), body: BlockStatement(BlockStatement { span: Span { start: 512, end: 544 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 516, end: 542 }, node_id: Cell { value: NodeId(0) }, expression: CallExpression(CallExpression { span: Span { start: 516, end: 541 }, node_id: Cell { value: NodeId(0) }, optional: false, pure: false, callee: StaticMemberExpression(StaticMemberExpression { span: Span { start: 516, end: 532 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 516, end: 522 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "assert" }), property: IdentifierName { span: Span { start: 523, end: 532 }, node_id: Cell { value: NodeId(0) }, name: "sameValue" } }), type_arguments: None, arguments: Vec([Identifier(IdentifierReference { span: Span { start: 533, end: 537 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "attr" }), NumericLiteral(NumericLiteral { span: Span { start: 539, end: 540 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("1"), value: 1.0 })]) }) })]) }) })
- FAIL `test/built-ins/Proxy/has/trap-is-undefined-using-with.js`: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 492, end: 567 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 497, end: 503 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "target" }), body: BlockStatement(BlockStatement { span: Span { start: 505, end: 567 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 509, end: 537 }, node_id: Cell { value: NodeId(0) }, expression: CallExpression(CallExpression { span: Span { start: 509, end: 536 }, node_id: Cell { value: NodeId(0) }, optional: false, pure: false, callee: StaticMemberExpression(StaticMemberExpression { span: Span { start: 509, end: 525 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 509, end: 515 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "assert" }), property: IdentifierName { span: Span { start: 516, end: 525 }, node_id: Cell { value: NodeId(0) }, name: "sameValue" } }), type_arguments: None, arguments: Vec([Identifier(IdentifierReference { span: Span { start: 526, end: 532 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "length" }), NumericLiteral(NumericLiteral { span: Span { start: 534, end: 535 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("0"), value: 0.0 })]) }) }), ExpressionStatement(ExpressionStatement { span: Span { start: 540, end: 565 }, node_id: Cell { value: NodeId(0) }, expression: CallExpression(CallExpression { span: Span { start: 540, end: 564 }, node_id: Cell { value: NodeId(0) }, optional: false, pure: false, callee: StaticMemberExpression(StaticMemberExpression { span: Span { start: 540, end: 556 }, node_id: Cell { value: NodeId(0) }, optional: false, object: Identifier(IdentifierReference { span: Span { start: 540, end: 546 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "assert" }), property: IdentifierName { span: Span { start: 547, end: 556 }, node_id: Cell { value: NodeId(0) }, name: "sameValue" } }), type_arguments: None, arguments: Vec([Identifier(IdentifierReference { span: Span { start: 557, end: 560 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "foo" }), NumericLiteral(NumericLiteral { span: Span { start: 562, end: 563 }, node_id: Cell { value: NodeId(0) }, base: Decimal, raw: Some("3"), value: 3.0 })]) }) })]) }) })
- FAIL `test/built-ins/Proxy/has/trap-is-undefined-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/has/trap-is-undefined.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/has/call-with.js`: bang error: 未対応の文: WithStatement(WithStatement { span: Span { start: 618, end: 639 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, object: Identifier(IdentifierReference { span: Span { start: 623, end: 624 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "p" }), body: BlockStatement(BlockStatement { span: Span { start: 626, end: 639 }, node_id: Cell { value: NodeId(0) }, scope_id: Cell { value: None }, body: Vec([ExpressionStatement(ExpressionStatement { span: Span { start: 630, end: 637 }, node_id: Cell { value: NodeId(0) }, expression: ParenthesizedExpression(ParenthesizedExpression { span: Span { start: 630, end: 636 }, node_id: Cell { value: NodeId(0) }, expression: Identifier(IdentifierReference { span: Span { start: 631, end: 635 }, node_id: Cell { value: NodeId(0) }, reference_id: Cell { value: None }, name: "attr" }) }) })]) }) })
- FAIL `test/built-ins/Proxy/property-order.js`: bang error: assert failed: The `length` property comes before the `name` property on built-in functions
- FAIL `test/built-ins/Proxy/function-prototype.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/built-ins/Proxy/create-target-is-revoked-function-proxy.js`: bang error: assert.sameValue failed: object !== function ()
- FAIL `test/built-ins/Proxy/set/trap-is-null-receiver.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/built-ins/Proxy/set/boolean-trap-result-is-false-string-return-false.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/set/boolean-trap-result-is-false-undefined-return-false.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/set/boolean-trap-result-is-false-null-return-false.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/set/boolean-trap-result-is-false-boolean-return-false.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/set/boolean-trap-result-is-false-number-return-false.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/get-fn-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/setPrototypeOf/internals-call-order.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/setPrototypeOf/toboolean-trap-result-true-target-is-extensible.js`: bang error: assert.sameValue failed: 0 !== 1 (true - isExtensible is called)
- FAIL `test/built-ins/Proxy/deleteProperty/boolean-trap-result-boolean-false.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/get/trap-is-missing-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/get/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/get/trap-is-undefined-receiver.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/proxy-no-prototype.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- FAIL `test/built-ins/Proxy/apply/trap-is-missing-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/apply/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/apply/arguments-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/ownKeys/call-parameters-object-keys.js`: bang error: assert.sameValue failed: bar !== foo ()
- FAIL `test/built-ins/Proxy/ownKeys/call-parameters-object-getownpropertysymbols.js`: bang error: getOwnPropertySymbols はオブジェクトが必要
- FAIL `test/built-ins/Proxy/ownKeys/call-parameters-object-getownpropertynames.js`: bang error: assert.sameValue failed: bar !== foo ()
- FAIL `test/built-ins/Proxy/ownKeys/trap-is-undefined.js`: bang error: assert.sameValue failed: bar !== foo ()
