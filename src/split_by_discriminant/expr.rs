use proc_macro2::TokenStream;
use split_by_discriminant::ExtractFrom;
use syn::{
    Expr, ExprArray, ExprAssign, ExprAsync, ExprAwait, ExprBinary, ExprBlock, ExprBreak, ExprCall,
    ExprCast, ExprClosure, ExprConst, ExprContinue, ExprField, ExprForLoop, ExprGroup, ExprIf,
    ExprIndex, ExprInfer, ExprLet, ExprLit, ExprLoop, ExprMacro, ExprMatch, ExprMethodCall,
    ExprParen, ExprPath, ExprRange, ExprRawAddr, ExprReference, ExprRepeat, ExprReturn, ExprStruct,
    ExprTry, ExprTryBlock, ExprTuple, ExprUnary, ExprUnsafe, ExprWhile, ExprYield,
};

use super::BiosynExtractor;

impl_extract_from!(Expr, Array, ExprArray);
impl_extract_from!(Expr, Assign, ExprAssign);
impl_extract_from!(Expr, Async, ExprAsync);
impl_extract_from!(Expr, Await, ExprAwait);
impl_extract_from!(Expr, Binary, ExprBinary);
impl_extract_from!(Expr, Block, ExprBlock);
impl_extract_from!(Expr, Break, ExprBreak);
impl_extract_from!(Expr, Call, ExprCall);
impl_extract_from!(Expr, Cast, ExprCast);
impl_extract_from!(Expr, Closure, ExprClosure);
impl_extract_from!(Expr, Const, ExprConst);
impl_extract_from!(Expr, Continue, ExprContinue);
impl_extract_from!(Expr, Field, ExprField);
impl_extract_from!(Expr, ForLoop, ExprForLoop);
impl_extract_from!(Expr, Group, ExprGroup);
impl_extract_from!(Expr, If, ExprIf);
impl_extract_from!(Expr, Index, ExprIndex);
impl_extract_from!(Expr, Infer, ExprInfer);
impl_extract_from!(Expr, Let, ExprLet);
impl_extract_from!(Expr, Lit, ExprLit);
impl_extract_from!(Expr, Loop, ExprLoop);
impl_extract_from!(Expr, Macro, ExprMacro);
impl_extract_from!(Expr, Match, ExprMatch);
impl_extract_from!(Expr, MethodCall, ExprMethodCall);
impl_extract_from!(Expr, Paren, ExprParen);
impl_extract_from!(Expr, Path, ExprPath);
impl_extract_from!(Expr, Range, ExprRange);
impl_extract_from!(Expr, RawAddr, ExprRawAddr);
impl_extract_from!(Expr, Reference, ExprReference);
impl_extract_from!(Expr, Repeat, ExprRepeat);
impl_extract_from!(Expr, Return, ExprReturn);
impl_extract_from!(Expr, Struct, ExprStruct);
impl_extract_from!(Expr, Try, ExprTry);
impl_extract_from!(Expr, TryBlock, ExprTryBlock);
impl_extract_from!(Expr, Tuple, ExprTuple);
impl_extract_from!(Expr, Unary, ExprUnary);
impl_extract_from!(Expr, Unsafe, ExprUnsafe);
impl_extract_from!(Expr, While, ExprWhile);
impl_extract_from!(Expr, Yield, ExprYield);
impl_extract_from!(Expr, Verbatim, TokenStream);
