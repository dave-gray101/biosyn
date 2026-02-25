use split_by_discriminant::ExtractFrom;
use syn::{Expr, Item, Local, Stmt, StmtMacro};

use super::BiosynExtractor;

impl_extract_from!(Stmt, Local, Local);

impl_extract_from!(Stmt, Item, Item);

// special case: Stmt::Expr is a tuple with a trailing semi-colon flag
impl ExtractFrom<Stmt, Expr> for BiosynExtractor {
    fn extract_from<'a>(&self, t: &'a mut Stmt) -> Option<&'a mut Expr> {
        if let Stmt::Expr(v, _) = t {
            Some(v)
        } else {
            None
        }
    }
}

impl_extract_from!(Stmt, Macro, StmtMacro);
