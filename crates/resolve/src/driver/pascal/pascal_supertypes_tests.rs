use super::pascal_fixture::{pnode, project};
use super::{pascal_supertypes, PascalMemo};
use ::shared::NodeKind;

const TYPES: &str = "  TBase = class(TObject)
  TChild = class sealed (Base.TBase, IFoo,
    Ns::IBar)
  end;
  TMeta = CLASS abstract(TFoo, object, metaclass)
  end;
  TPlain = class
  end;
  TEnd = record
";

#[test]
fn zut_pascal_supertypes() {
    let ctx = project(&[("u.pas", TYPES)], vec![]);
    let memo = PascalMemo::default();
    let rows: [(&str, u32, Vec<&str>); 5] = [
        ("base", 1, vec!["TObject"]),
        ("child", 2, vec!["TBase", "IFoo", "IBar"]),
        ("meta", 5, vec!["TFoo"]),
        ("plain", 7, vec![]),
        ("end", 9, vec![]),
    ];
    for (id, line, expected) in rows {
        let cls = pnode(id, NodeKind::Class, id, id, "u.pas", line);
        assert_eq!(&*pascal_supertypes(&cls, &ctx, &memo), expected, "{id}");
    }
}
