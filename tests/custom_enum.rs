use expect_test::expect;
use rust_query::{
    Database, IntoExpr, StorableTyp,
    migration::{Config, schema},
};

#[derive(Debug, PartialEq, StorableTyp)]
pub enum Quality {
    Foo,
    Bar,
}

#[schema(Schema)]
#[version(0..=1)]
pub mod vN {
    use crate::Quality;

    pub struct Item {
        pub quality: Quality,
    }

    pub struct Migrating {
        #[version(..1)]
        pub before: Quality,
        #[version(1..)]
        pub after: Quality,
    }
}
use crate::v0::*;

#[test]
fn test() {
    let db = Database::new(Config::open_in_memory());
    db.transaction_mut_ok(|txn| {
        let id = txn.insert_ok(Item {
            quality: Quality::Foo,
        });

        assert_eq!(txn.query_one(&id.into_expr().quality), Quality::Foo);
        assert_eq!(txn.lazy(id).quality, Quality::Foo)
    });

    let sql = "SELECT sql FROM sqlite_schema WHERE name = 'item'";
    let res: String = db
        .rusqlite_connection()
        .query_one(sql, (), |row| row.get(0))
        .unwrap();
    expect![[r#"CREATE TABLE "item" ("id" INTEGER PRIMARY KEY, "quality" TEXT NOT NULL CHECK ("quality" IN ('bar', 'foo'))) STRICT"#]].assert_eq(&res);
}

#[test]
fn migrate() {
    Database::migrator(Config::open_in_memory())
        .unwrap()
        .migrate(|txn| v0::migrate::Schema {
            migrating: txn.migrate_ok(|old: rust_query::Lazy<'_, Migrating>| {
                v0::migrate::Migrating {
                    // migration is possible even if clone is not implemented
                    after: match old.before {
                        Quality::Foo => Quality::Foo,
                        Quality::Bar => Quality::Bar,
                    },
                }
            }),
        });
}
