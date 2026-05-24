use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct JsxNoLeakedRender;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow potentially unintended JavaScript values from leaking into rendered
    /// JSX through short-circuit conditional expressions.
    ///
    /// ### Why is this bad?
    ///
    /// React renders falsy values like `0` and `NaN` as text. A common pattern such
    /// as `arr.length && <Component/>` will render `0` to the DOM when `arr` is
    /// empty, instead of rendering nothing. Using a strict boolean condition (or
    /// the ternary form) avoids the leak.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```tsx
    /// const Component = ({ items }: { items: string[] }) => {
    ///   return <div>{items.length && <List items={items} />}</div>;
    /// };
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```tsx
    /// const Component = ({ items }: { items: string[] }) => {
    ///   return <div>{items.length > 0 && <List items={items} />}</div>;
    /// };
    /// ```
    JsxNoLeakedRender(tsgolint),
    typescript,
    nursery,
    version = "next",
);

impl Rule for JsxNoLeakedRender {}
