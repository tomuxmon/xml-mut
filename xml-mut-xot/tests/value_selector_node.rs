use xml_mut_data::{
    DeleteClause, GetClause, Mutation, NodePath, PathVariant, Predicate, PredicateEquals,
    PredicateExists, SetClause, ValueAssignment, ValuePath, ValueSelector, ValueVariant,
    WhereClause,
};
use xml_mut_xot::prelude::{Error, Valueable};
use xot::Xot;

fn apply_mutation(xml: &str, mutation: &Mutation) -> Result<String, Error> {
    let mut xot = Xot::new();
    let root = xot.parse(xml).expect("valid xml");
    let doc_el = xot.document_element(root).expect("root element");
    let ops = xot.get_operations_all(doc_el, &[mutation])?;
    xot.apply_all(&ops)?;
    Ok(xot.to_string(root).expect("serialize xml"))
}

#[test]
fn delete_matched_node_via_node_selector() {
    let xml = r#"<root><data name="some"><value>a</value></data><data name="other"><value>b</value></data><data name="some"><value>c</value></data></root>"#;
    let mutation = Mutation {
        get_clause: GetClause {
            get_word: "get",
            node_selector: NodePath {
                path: vec!["root", "data"],
            },
        },
        where_clause: Some(WhereClause {
            where_word: "where",
            predicates: vec![Predicate::Equals(PredicateEquals {
                left_side: ValuePath {
                    node_path: NodePath { path: vec![] },
                    selector: ValueSelector::Attribute("name"),
                },
                right_side: ValueVariant::LiteralString("some"),
            })],
        }),
        set_clause: None,
        delete_clause: Some(DeleteClause {
            delete_word: "delete",
            targets: vec![PathVariant::Value(ValuePath {
                node_path: NodePath { path: vec![] },
                selector: ValueSelector::Node,
            })],
        }),
    };

    let result = apply_mutation(xml, &mutation).expect("delete [Node] should succeed");
    assert_eq!(
        result,
        r#"<root><data name="other"><value>b</value></data></root>"#
    );
}

#[test]
fn delete_child_node_via_node_selector() {
    let xml = r#"<root><data><value>a</value><keep>b</keep></data></root>"#;
    let mutation = Mutation {
        get_clause: GetClause {
            get_word: "get",
            node_selector: NodePath {
                path: vec!["root", "data"],
            },
        },
        where_clause: None,
        set_clause: None,
        delete_clause: Some(DeleteClause {
            delete_word: "delete",
            targets: vec![PathVariant::Value(ValuePath {
                node_path: NodePath {
                    path: vec!["value"],
                },
                selector: ValueSelector::Node,
            })],
        }),
    };

    let result = apply_mutation(xml, &mutation).expect("delete value[Node] should succeed");
    assert_eq!(result, r#"<root><data><keep>b</keep></data></root>"#);
}

#[test]
fn delete_missing_child_node_returns_delete_nothing() {
    let xml = r#"<root><data><keep>b</keep></data></root>"#;
    let mutation = Mutation {
        get_clause: GetClause {
            get_word: "get",
            node_selector: NodePath {
                path: vec!["root", "data"],
            },
        },
        where_clause: None,
        set_clause: None,
        delete_clause: Some(DeleteClause {
            delete_word: "delete",
            targets: vec![PathVariant::Value(ValuePath {
                node_path: NodePath {
                    path: vec!["missing"],
                },
                selector: ValueSelector::Node,
            })],
        }),
    };

    let err = apply_mutation(xml, &mutation).expect_err("missing child should fail");
    assert!(matches!(err, Error::DeleteNothing(_)));
}

#[test]
fn set_node_selector_is_invalid() {
    let xml = r#"<root><data/></root>"#;
    for target_path in [vec![], vec!["missing"]] {
        let mutation = Mutation {
            get_clause: GetClause {
                get_word: "get",
                node_selector: NodePath {
                    path: vec!["root", "data"],
                },
            },
            where_clause: None,
            set_clause: Some(SetClause {
                set_word: "set",
                assignments: vec![ValueAssignment {
                    target: ValuePath {
                        node_path: NodePath { path: target_path },
                        selector: ValueSelector::Node,
                    },
                    source: ValueVariant::LiteralString("x"),
                }],
            }),
            delete_clause: None,
        };

        let err = apply_mutation(xml, &mutation).expect_err("set [Node] should fail");
        assert!(matches!(err, Error::SetNodeIsInvalid));
    }
}

#[test]
fn set_from_node_selector_source_fails_cleanly() {
    let xml = r#"<root><data><sub/></data></root>"#;
    let mutation = Mutation {
        get_clause: GetClause {
            get_word: "get",
            node_selector: NodePath {
                path: vec!["root", "data"],
            },
        },
        where_clause: None,
        set_clause: Some(SetClause {
            set_word: "set",
            assignments: vec![ValueAssignment {
                target: ValuePath {
                    node_path: NodePath { path: vec![] },
                    selector: ValueSelector::Attribute("a"),
                },
                source: ValueVariant::Selector(ValuePath {
                    node_path: NodePath { path: vec!["sub"] },
                    selector: ValueSelector::Node,
                }),
            }],
        }),
        delete_clause: None,
    };

    let err = apply_mutation(xml, &mutation).expect_err("assigning from [Node] should fail");
    assert!(matches!(err, Error::AssignmentSourceValueNotFound(_)));
}

#[test]
fn where_exists_and_equals_with_node_selector() {
    let xml = r#"<root><data id="1"><target/></data><data id="2"/></root>"#;
    let mutation_exists = Mutation {
        get_clause: GetClause {
            get_word: "get",
            node_selector: NodePath {
                path: vec!["root", "data"],
            },
        },
        where_clause: Some(WhereClause {
            where_word: "where",
            predicates: vec![Predicate::Exists(PredicateExists {
                exists_word: "exists",
                path: PathVariant::Value(ValuePath {
                    node_path: NodePath {
                        path: vec!["target"],
                    },
                    selector: ValueSelector::Node,
                }),
            })],
        }),
        set_clause: None,
        delete_clause: Some(DeleteClause {
            delete_word: "delete",
            targets: vec![PathVariant::Value(ValuePath {
                node_path: NodePath { path: vec![] },
                selector: ValueSelector::Node,
            })],
        }),
    };

    let result = apply_mutation(xml, &mutation_exists).expect("exists target[Node] should work");
    assert_eq!(result, r#"<root><data id="2"/></root>"#);

    let mutation_equals = Mutation {
        where_clause: Some(WhereClause {
            where_word: "where",
            predicates: vec![Predicate::Equals(PredicateEquals {
                left_side: ValuePath {
                    node_path: NodePath { path: vec![] },
                    selector: ValueSelector::Node,
                },
                right_side: ValueVariant::LiteralString("anything"),
            })],
        }),
        ..mutation_exists
    };

    let result = apply_mutation(xml, &mutation_equals).expect("[Node] == str should not fail");
    assert_eq!(result, xml);
}
