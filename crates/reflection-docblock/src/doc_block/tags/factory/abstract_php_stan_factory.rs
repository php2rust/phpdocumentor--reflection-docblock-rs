//! Port of `Tags\Factory\AbstractPHPStanFactory`: parses a tag line with
//! phpstan/phpdoc-parser and gives the node to the first factory that
//! supports it.
//!
//! Upstream: phpdocumentor/reflection-docblock src/DocBlock/Tags/Factory/AbstractPHPStanFactory.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpdocumentor_type_resolver::Context;
use php2rs_phpstan_phpdoc_parser::ParserConfig;
use php2rs_phpstan_phpdoc_parser::ast::php_doc::PhpDocTagValueNode;
use php2rs_phpstan_phpdoc_parser::ast::{AttributeValue, Node};
use php2rs_phpstan_phpdoc_parser::lexer::{Lexer, Token, TokenKind};
use php2rs_phpstan_phpdoc_parser::parser::{
    ConstExprParser, PhpDocParser, TokenIterator, TypeParser,
};

use crate::doc_block::description_factory::DescriptionFactory;
use crate::doc_block::tag::Tag;
use crate::doc_block::tags::InvalidTag;
use crate::doc_block::tags::factory::PHPStanFactory;
use crate::exception::{PHPSTAN_PARSER_EXCEPTION, is_runtime_exception};

/// `Tags\Factory\AbstractPHPStanFactory`: parses a tag line with
/// phpstan/phpdoc-parser and gives the node to the first factory that supports
/// it.
pub struct AbstractPHPStanFactory {
    parser: PhpDocParser,
    lexer: Lexer,
    factories: Vec<Box<dyn PHPStanFactory>>,
}

impl fmt::Debug for AbstractPHPStanFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AbstractPHPStanFactory")
            .field("factories", &self.factories.len())
            .finish_non_exhaustive()
    }
}

impl AbstractPHPStanFactory {
    /// `new AbstractPHPStanFactory(...$factories)`.
    #[must_use]
    pub fn new(factories: Vec<Box<dyn PHPStanFactory>>) -> Self {
        let config = ParserConfig::new(true, true, false);
        let const_parser = ConstExprParser::new(config);
        Self {
            lexer: Lexer::new(config),
            parser: PhpDocParser::new(
                config,
                TypeParser::new(config, const_parser.clone()),
                const_parser,
            ),
            factories,
        }
    }

    /// `create($tagLine, $context)`. The description factory comes with
    /// the call (see [`PHPStanFactory`]).
    ///
    /// # Errors
    ///
    /// None of its own: an error of a factory that is a `RuntimeException`
    /// or a parser error becomes an `InvalidTag`; another error is
    /// passed on.
    pub fn create(
        &self,
        tag_line: &str,
        context: Option<&Context>,
        descriptions: &DescriptionFactory<'_>,
    ) -> Result<Box<dyn Tag>, Thrown> {
        let mut tokens = self.tokenize_line(tag_line);
        let mut ast = self.parser.parse_tag(&mut tokens);
        if let Some(description) = description_of_value(&ast.value) {
            let joined = format!("{description}{}", tokens.join_until(&[TokenKind::End]));
            ast.value.set_attribute(
                "description",
                Some(AttributeValue::String(
                    joined.trim_end_matches('\n').to_owned(),
                )),
            );
        }
        let default_context = Context::new("", Vec::new());
        let context = context.unwrap_or(&default_context);
        for factory in &self.factories {
            if factory.supports(&ast, context) {
                return match factory.create(&ast, context, descriptions) {
                    Ok(tag) => Ok(tag),
                    Err(e) if is_runtime_exception(&e) => Ok(Box::new(
                        InvalidTag::create(&ast.value.to_string(), "method").with_error(e),
                    )),
                    Err(e) if e.class == PHPSTAN_PARSER_EXCEPTION => Ok(Box::new(
                        InvalidTag::create(&ast.value.to_string(), &ast.name).with_error(e),
                    )),
                    Err(e) => Err(e),
                };
            }
        }
        Ok(Box::new(InvalidTag::create(
            &ast.value.to_string(),
            &ast.name,
        )))
    }

    /// `tokenizeLine($tagLine)`: continuation lines start with `* ` so the
    /// parser reads a `TOKEN_PHPDOC_EOL`, which then loses it again.
    fn tokenize_line(&self, tag_line: &str) -> TokenIterator {
        let tag_line = tag_line.replace('\n', "\n* ");
        let tokens = self.lexer.tokenize(&format!("{tag_line}\n"));
        let fixed = tokens
            .into_iter()
            .map(|token| {
                if token.kind == TokenKind::PhpdocEol {
                    Token::new(
                        token.value.trim_matches(['*', ' ', '\t']),
                        token.kind,
                        token.line,
                    )
                } else {
                    token
                }
            })
            .collect();
        TokenIterator::new(fixed, 0)
    }
}

/// `$value->description` when the value node has that property.
const fn description_of_value(value: &PhpDocTagValueNode) -> Option<&str> {
    macro_rules! with_description {
        ($($variant:ident),+) => {
            match value {
                $(PhpDocTagValueNode::$variant(node) => Some(node.description.as_str()),)+
                _ => None,
            }
        };
    }
    with_description!(
        AssertMethod,
        AssertProperty,
        Assert,
        Deprecated,
        Doctrine,
        Extends,
        Implements,
        Method,
        Mixin,
        ParamClosureThis,
        ParamImmediatelyInvokedCallable,
        ParamLaterInvokedCallable,
        ParamOut,
        Param,
        Property,
        PureUnlessCallableIsImpure,
        PureUnlessParameterIsPassed,
        RequireExtends,
        RequireImplements,
        Return,
        Sealed,
        SelfOut,
        Template,
        Throws,
        TypelessParam,
        Uses,
        Var
    )
}
