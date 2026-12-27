use crate::prelude::*;
use nom::{
    IResult, Parser,
    bytes::complete::{tag, take_until},
    character::complete::{multispace0, multispace1},
    combinator::opt,
    multi::separated_list1,
    sequence::delimited,
};
use xml_mut_data::{Statement, XmlMutGrammar};

fn block_comment(s: &str) -> IResult<&str, &str> {
    let (s, comment) = delimited(tag("/*"), take_until("*/"), tag("*/")).parse(s)?;
    Ok((s, comment))
}

// TODO: impl line comment

pub fn statement<'a>(s: &'a str) -> IResult<&'a str, Statement<'a>> {
    let (s, comment) = opt(block_comment).parse(s)?;
    if let Some(comment) = comment {
        return Ok((s, Statement::Comment(comment)));
    }
    let (s, res) = mutation(s)?;
    Ok((s, Statement::Mutation(res)))
}

pub fn xml_mut_grammar<'a>(s: &'a str) -> IResult<&'a str, XmlMutGrammar<'a>> {
    let (s, _) = multispace0(s)?;
    let (s, statements) = separated_list1(multispace1, statement).parse(s)?;
    let (s, _) = multispace0(s)?;

    Ok((s, XmlMutGrammar { statements }))
}
