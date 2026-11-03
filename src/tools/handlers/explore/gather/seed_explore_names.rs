//! Seed each named definition, with the pinned overload and natural-language corroboration rules.
use std::collections::HashSet;
use crate::shared::{Node,NodeKind};
use crate::store::NameSubstringOptions;
use crate::tools::{project::IndexedProject,graph::{reader::GraphReader,traversal::GraphTraverser},handlers::{focus::in_focus,symbols::find_all_symbols},search::scoring::normalize_name_token};
use super::{ExploreGather,explore_query_tokens,is_precise_token,is_identifier_shaped_token,is_seed_test_path,is_interface_owned_member};
pub(crate) fn seed_explore_names(project:&IndexedProject,g:&mut ExploreGather,prefixes:Option<&[String]>)->Result<(),String> {
 let tokens=explore_query_tokens(&g.match_query)?;let lower=tokens.iter().map(|s|s.to_lowercase()).collect::<HashSet<_>>();
 let project_names=project.project_name_tokens();
 let types=tokens.iter().filter(|t|t.len()>=4&&t.as_bytes().first().is_some_and(u8::is_ascii_uppercase)&&t.as_bytes().iter().skip(1).take(3).all(u8::is_ascii_alphanumeric)&&!project_names.is_some_and(|n|n.contains(&normalize_name_token(t)))).map(|t|t.to_lowercase()).collect::<Vec<_>>();
 let in_named=|n:&Node|types.iter().any(|t|n.file_path.to_lowercase().contains(t)||n.qualified_name.to_lowercase().contains(t));
 let callable=|kind|matches!(kind,NodeKind::Method|NodeKind::Function|NodeKind::Component);
 let seedable=|kind|callable(kind)||matches!(kind,NodeKind::Variable|NodeKind::Constant);
 let body=|n:&Node|n.end_line.saturating_sub(n.start_line);
 for token in tokens {
  let qualified=token.contains('.')||token.contains("::")||token.contains('/');
  let raw=if qualified {find_all_symbols(project,&token).nodes} else {project.graph().nodes_by_name(&token)};
  let inside=raw.iter().filter(|n|in_focus(&n.file_path,prefixes)).cloned().collect::<Vec<_>>();
  if is_precise_token(&token) {for n in &inside {if matches!(n.kind,NodeKind::Interface|NodeKind::TypeAlias|NodeKind::Enum|NodeKind::EnumMember|NodeKind::Namespace)&&n.name.to_lowercase()==token.to_lowercase() {g.named_type_files.insert(n.file_path.clone());}}}
  let mut candidates=inside.into_iter().filter(|n|seedable(n.kind)&&!is_seed_test_path(&n.file_path)).collect::<Vec<_>>();
  candidates.sort_by(|a,b|(body(b)>1).cmp(&(body(a)>1)).then(body(b).cmp(&body(a))));
  if candidates.is_empty()&&!qualified&&token.as_bytes().windows(2).any(|w|w[0].is_ascii_lowercase()&&w[1].is_ascii_uppercase()) {
   let options=NameSubstringOptions{kinds:vec![NodeKind::Function,NodeKind::Method,NodeKind::Component,NodeKind::Variable,NodeKind::Constant],limit:60,..Default::default()};
   let needle=token.to_lowercase();
   candidates=project.graph().store().nodes_by_name_substring(&token,&options).map_err(|e|e.to_string())?.into_iter().map(|r|r.node).filter(|n|!is_seed_test_path(&n.file_path)&&in_focus(&n.file_path,prefixes)).filter(|n|n.name.to_lowercase().find(&needle).is_some_and(|i|if i==0 {n.name.len()>token.len()} else {n.name.as_bytes().get(i).is_some_and(u8::is_ascii_uppercase)})).collect();
   candidates.sort_by_key(|n|crate::tools::search::js_length(&n.name));candidates.truncate(3);
  }
  if raw.is_empty()&&candidates.is_empty()&&is_identifier_shaped_token(&token) {g.unresolved_names.push(token.clone());}
  if !is_precise_token(&token) {candidates.retain(|n|{
   let file_nodes=project.graph().nodes_by_file(&n.file_path);let interfaces=file_nodes.iter().filter(|n|n.kind==NodeKind::Interface).collect::<Vec<_>>();
   file_nodes.iter().filter(|m|!matches!(m.kind,NodeKind::Property|NodeKind::Method)||!interfaces.iter().any(|i|m.start_line>=i.start_line&&m.end_line<=i.end_line)).any(|m|m.name.to_lowercase()!=token.to_lowercase()&&lower.contains(&m.name.to_lowercase()))
  });}
  let candidate_count=candidates.len();
  let (picks,tier)=if candidates.len()<=3 {
   let traverser=GraphTraverser::new(project.graph());let counts=candidates.iter().map(|n|traverser.get_callers(&n.id,1).len()).collect::<Vec<_>>();let max=counts.iter().copied().max().unwrap_or(1).max(1);
   let tier=candidates.iter().enumerate().filter(|(i,_)|*i==0||counts[*i] as f64>=max as f64*0.25).map(|(_,n)|n.id.clone()).collect::<HashSet<_>>();(candidates,tier)
  } else {let mut ctx=candidates.iter().filter(|n|in_named(n)).cloned().collect::<Vec<_>>();if ctx.is_empty() {ctx.extend(candidates.into_iter().take(1));} else {ctx.truncate(4);}let tier=ctx.iter().map(|n|n.id.clone()).collect();(ctx,tier)};
  for n in picks {if qualified&&candidate_count<=3&&callable(n.kind) {g.exact_ids.insert(n.id.clone());}g.named_ids.insert(n.id.clone());if tier.contains(&n.id)&&!is_interface_owned_member(project,&n) {if g.tier_ids.insert(n.id.clone()) {g.tier_order.push(n.id.clone());}}g.subgraph.insert(n);}
 }
 Ok(())
}
