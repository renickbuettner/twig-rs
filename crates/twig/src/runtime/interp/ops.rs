//! Unary and binary operators.

use super::Interp;
use crate::ast::{Node, NodeKind as K};
use crate::error::Error;
use crate::runtime::scope::Scope;
use crate::value::Value;
use crate::value::php::{self, BinOp};

fn bin_op(kind: K) -> Option<BinOp> {
    Some(match kind {
        K::AddBinary => BinOp::Add,
        K::SubBinary => BinOp::Sub,
        K::MulBinary => BinOp::Mul,
        K::DivBinary => BinOp::Div,
        K::FloorDivBinary => BinOp::FloorDiv,
        K::ModBinary => BinOp::Mod,
        K::PowerBinary => BinOp::Pow,
        K::ConcatBinary => BinOp::Concat,
        K::EqualBinary => BinOp::Eq,
        K::NotEqualBinary => BinOp::Ne,
        K::LessBinary => BinOp::Lt,
        K::GreaterBinary => BinOp::Gt,
        K::LessEqualBinary => BinOp::Le,
        K::GreaterEqualBinary => BinOp::Ge,
        K::SpaceshipBinary => BinOp::Spaceship,
        K::SameAsBinary => BinOp::Same,
        K::NotSameAsBinary => BinOp::NotSame,
        K::BitwiseAndBinary => BinOp::BitAnd,
        K::BitwiseOrBinary => BinOp::BitOr,
        K::BitwiseXorBinary => BinOp::BitXor,
        K::InBinary => BinOp::In,
        K::NotInBinary => BinOp::NotIn,
        K::StartsWithBinary => BinOp::StartsWith,
        K::EndsWithBinary => BinOp::EndsWith,
        _ => return None,
    })
}

impl Interp<'_> {
    pub(crate) fn eval_unary(&mut self, node: &Node, scope: &mut Scope) -> Result<Value, Error> {
        let Some(inner) = node.node("node") else {
            return Ok(Value::Null);
        };
        let v = self.eval(inner, scope)?;
        match node.kind() {
            K::NotUnary => Ok(Value::Bool(!php::truthy(&v))),
            K::NegUnary => php::neg(&v).map_err(|e| self.locate(e.into(), scope, node.line())),
            K::PosUnary => php::pos(&v).map_err(|e| self.locate(e.into(), scope, node.line())),
            K::StringCastUnary => Ok(Value::from(
                php::to_php_string(&self.access(), &v).map_err(Error::from)?,
            )),
            K::SpreadUnary => Ok(v),
            _ => Err(Error::not_implemented("unary operator")),
        }
    }

    pub(crate) fn eval_binary(&mut self, node: &Node, scope: &mut Scope) -> Result<Value, Error> {
        let kind = node.kind();
        let (Some(l), Some(r)) = (node.node("left"), node.node("right")) else {
            return Err(Error::not_implemented("binary operator without operands"));
        };
        match kind {
            K::AndBinary => {
                let a = self.eval(l, scope)?;
                if !php::truthy(&a) {
                    return Ok(Value::Bool(false));
                }
                let b = self.eval(r, scope)?;
                return Ok(Value::Bool(php::truthy(&b)));
            }
            K::OrBinary => {
                let a = self.eval(l, scope)?;
                if php::truthy(&a) {
                    return Ok(Value::Bool(true));
                }
                let b = self.eval(r, scope)?;
                return Ok(Value::Bool(php::truthy(&b)));
            }
            K::XorBinary => {
                let a = self.eval(l, scope)?;
                let b = self.eval(r, scope)?;
                return Ok(Value::Bool(php::truthy(&a) != php::truthy(&b)));
            }
            K::ElvisBinary | K::NullCoalesceBinary => {
                let Some(test) = node.node("test") else {
                    return self.eval(l, scope);
                };
                let t = self.eval(test, scope)?;
                return if php::truthy(&t) {
                    self.eval(l, scope)
                } else {
                    self.eval(r, scope)
                };
            }
            K::RangeBinary => {
                let a = self.eval(l, scope)?;
                let b = self.eval(r, scope)?;
                return crate::ext::core::functions::range::range(&a, &b, &Value::Int(1))
                    .map_err(|e| self.locate(e, scope, node.line()));
            }
            K::MatchesBinary => {
                let subject = self.eval(l, scope)?;
                let pattern = self.eval(r, scope)?;
                self.line = node.line();
                let acc = self.access();
                let (p, sub) = (
                    php::to_php_string(&acc, &pattern).map_err(Error::from)?,
                    php::to_php_string(&acc, &subject).map_err(Error::from)?,
                );
                return crate::runtime::pcre::matches(&p, &sub)
                    .map(Value::Bool)
                    .map_err(|e| self.locate(e, scope, node.line()));
            }
            K::HasSomeBinary | K::HasEveryBinary => {
                let subject = self.eval(l, scope)?;
                let f = self.eval(r, scope)?;
                self.line = node.line();
                return self.has_some_every(
                    kind == K::HasSomeBinary,
                    &subject,
                    &f,
                    node.line(),
                    scope,
                );
            }
            K::SetBinary | K::SequenceDestructuringSetBinary | K::ObjectDestructuringSetBinary => {
                return Err(Error::not_implemented("destructuring assignment"));
            }
            _ => {}
        }
        let a = self.eval(l, scope)?;
        let b = self.eval(r, scope)?;
        let Some(op) = bin_op(kind) else {
            return Err(Error::not_implemented(format!(
                "operator {}",
                kind.php_name()
            )));
        };
        self.line = node.line();
        php::binary(&self.access(), op, &a, &b)
            .map_err(|e| self.locate(e.into(), scope, node.line()))
    }

    fn has_some_every(
        &mut self,
        some: bool,
        subject: &Value,
        f: &Value,
        line: usize,
        scope: &Scope,
    ) -> Result<Value, Error> {
        let name = if some { "some" } else { "every" };
        let Value::Array(items) = subject else {
            return Err(self.runtime_error(
                scope,
                format!(
                    "The \"has {name}\" operator expects a sequence or a mapping, got \"{}\".",
                    subject.type_name()
                ),
                line,
            ));
        };
        for (k, v) in items.iter() {
            let r = self.call_closure(f, vec![v.clone(), k.to_value()], line)?;
            let t = php::truthy(&r);
            if some && t {
                return Ok(Value::Bool(true));
            }
            if !some && !t {
                return Ok(Value::Bool(false));
            }
        }
        Ok(Value::Bool(!some))
    }
}
