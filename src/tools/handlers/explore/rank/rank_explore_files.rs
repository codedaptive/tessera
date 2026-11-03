//! Relative floor, restart mass, buried signature-type rescue and the pinned file comparator.
use std::collections::{HashMap,HashSet};
use crate::shared::{NodeKind,EdgeKind};
use crate::tools::{project::IndexedProject,graph::reader::GraphReader,handlers::focus::in_focus};
use super::{RankedExplore,ExploreFileGroup,group_explore_files,compute_graph_relevance};
use super::super::{gather::{ExploreGather,is_type_kind},flow::ExploreFlow};
pub(crate) fn rank_explore_files(project:&IndexedProject,g:&mut ExploreGather,flow:&ExploreFlow,prefixes:Option<&[String]>)->Result<RankedExplore,String> {
 let mut all=group_explore_files(project,g);let grouped=all.len();
 let mentions_tests=g.match_query.to_lowercase().split(|c:char|!c.is_ascii_alphanumeric()&&c!='_').any(|s|matches!(s,"test"|"tests"|"testing"|"spec"|"verify"|"verifies"));
 let non_low=all.iter().filter(|f|!f.meta.low_value||f.meta.pinned).cloned().collect::<Vec<_>>();let candidates=if !mentions_tests&&non_low.len()>=2 {non_low} else {all.clone()};let past_low_value=candidates.len();
 let top=candidates.iter().map(|f|f.meta.score).fold(0.0,f64::max);let floor=(top*0.2).min(10.0).max(1.0);
 let mut relevant=candidates.iter().filter(|f|f.meta.score>=floor||f.meta.pinned).cloned().collect::<Vec<_>>();
 if relevant.len()<3 {let min=if relevant.is_empty() {f64::EPSILON} else {1.0};relevant=candidates.into_iter().filter(|f|f.meta.score>=min||f.meta.pinned).collect();relevant.sort_by(|a,b|b.meta.pinned.cmp(&a.meta.pinned).then(b.meta.score.total_cmp(&a.meta.score)).then(b.nodes.len().cmp(&a.nodes.len())));relevant.truncate(3);}
 let past_floor=relevant.len();let mut terms=Vec::new();for t in g.match_query.to_lowercase().split_whitespace().filter(|t|t.len()>=3) {if !terms.iter().any(|s|s==t) {terms.push(t.to_string());}}
 for f in &mut relevant {let hay=format!("{} {}",f.path.to_lowercase(),f.nodes.iter().map(|n|n.name.to_lowercase()).collect::<Vec<_>>().join(" "));f.meta.term_hits=terms.iter().filter(|t|hay.contains(t.as_str())).count();}
 let entries=g.subgraph.roots.iter().chain(&g.named_ids).cloned().collect::<HashSet<_>>();let damped=all.iter().filter(|f|f.meta.ambient_declaration&&!g.named_type_files.contains(&f.path)).map(|f|f.path.clone()).collect::<HashSet<_>>();
 let filtered_seeds=entries.iter().filter(|id|!g.subgraph.get(id).is_some_and(|n|damped.contains(&n.file_path))).cloned().collect::<HashSet<_>>();
 let ids=g.subgraph.nodes().iter().map(|n|n.id.clone()).collect::<Vec<_>>();let node_mass=compute_graph_relevance(&ids,&g.subgraph.edges,if filtered_seeds.is_empty() {&entries} else {&filtered_seeds});
 let mut masses:HashMap<String,f64>=HashMap::new();for n in g.subgraph.nodes() {*masses.entry(n.file_path.clone()).or_default()+=node_mass.get(&n.id).copied().unwrap_or(0.0);}
 for f in &all {if let Some(m)=masses.get_mut(&f.path) {*m*=f.meta.penalty;}}
 let max_graph=masses.values().copied().fold(0.0,f64::max);
 let mut central=relevant.iter().filter(|f|f.meta.term_hits>=1&&masses.get(&f.path).copied().unwrap_or(0.0)>0.0).collect::<Vec<_>>();central.sort_by(|a,b|masses[&b.path].total_cmp(&masses[&a.path]).then(b.meta.term_hits.cmp(&a.meta.term_hits)));let central=central.into_iter().take(2).map(|f|f.path.clone()).collect::<HashSet<_>>();
 let entry_files=g.subgraph.nodes().iter().filter(|n|entries.contains(&n.id)).map(|n|n.file_path.clone()).collect::<HashSet<_>>();let mut named_files=g.subgraph.nodes().iter().filter(|n|g.tier_ids.contains(&n.id)).map(|n|n.file_path.clone()).collect::<HashSet<_>>();
 let mut rescued=HashSet::new();let mut seen=HashSet::new();
 for seed in g.tier_order.clone() {let Some(n)=g.subgraph.get(&seed) else {continue;};if !matches!(n.kind,NodeKind::Function|NodeKind::Method|NodeKind::Component) {continue;}
  for e in project.graph().outgoing_edges(&seed,&[EdgeKind::References,EdgeKind::TypeOf,EdgeKind::Returns]) {
   let Some(t)=project.graph().node_by_id(&e.target) else {continue;};if !is_type_kind(t.kind)||g.named_ids.contains(&t.id)||!in_focus(&t.file_path,prefixes)||!seen.insert(t.id.clone()) {continue;}
   let hits=relevant.iter().find(|f|f.path==t.file_path).map_or(0,|f|f.meta.term_hits);
   if masses.get(&t.file_path).copied().unwrap_or(0.0)>=max_graph*0.06||hits>=2 {continue;}
   rescued.insert(t.file_path.clone());named_files.insert(t.file_path.clone());g.subgraph.insert(t.clone());
   if let Some(f)=relevant.iter_mut().find(|f|f.path==t.file_path) {if !f.nodes.iter().any(|n|n.id==t.id) {f.nodes.push(t.clone());}f.meta.score=f.meta.score.max(45.0);}
   else {let mut f=all.iter().find(|f|f.path==t.file_path).cloned().unwrap_or_else(||ExploreFileGroup{path:t.file_path.clone(),nodes:Vec::new(),meta:crate::tools::explore::diagnostics::ExploreCandidateMeta{penalty:1.0,..Default::default()}});if !f.nodes.iter().any(|n|n.id==t.id) {f.nodes.push(t);}f.meta.score=f.meta.score.max(45.0);relevant.push(f);}
  }
 }
 for f in &mut relevant {f.meta.graph_score=masses.get(&f.path).copied().unwrap_or(0.0);f.meta.central=central.contains(&f.path);f.meta.entry=entry_files.contains(&f.path);f.meta.named=named_files.contains(&f.path);f.meta.spine=f.nodes.iter().any(|n|flow.chain.iter().any(|s|s.node.id==n.id));}
 let gated=relevant.iter().filter(|f|f.meta.pinned||f.meta.graph_score>=max_graph*0.06||f.meta.central||f.meta.entry||rescued.contains(&f.path)||f.meta.term_hits>=2).cloned().collect::<Vec<_>>();let gate_applied=max_graph>0.0&&gated.len()>=2;if gate_applied {relevant=gated;}
 let multiterm=std::env::var("CODEGRAPH_RANK_NO_MULTITERM").ok().as_deref()!=Some("1");
 relevant.sort_by(|a,b|{
  let pins=b.meta.pinned.cmp(&a.meta.pinned);if !pins.is_eq() {return pins;}if a.meta.pinned {return g.pinned.iter().position(|p|p==&a.path).cmp(&g.pinned.iter().position(|p|p==&b.path));}
  let named=b.meta.named.cmp(&a.meta.named);if !named.is_eq() {return named;}
  let corr=|f:&ExploreFileGroup|multiterm&&f.meta.term_hits>=2&&(f.meta.entry||f.meta.central);let c=corr(b).cmp(&corr(a));if !c.is_eq() {return c;}
  if (a.meta.graph_score-b.meta.graph_score).abs()>max_graph*0.01 {return b.meta.graph_score.total_cmp(&a.meta.graph_score);}
  b.meta.term_hits.cmp(&a.meta.term_hits).then(a.meta.low_value.cmp(&b.meta.low_value)).then(a.meta.generated.cmp(&b.meta.generated)).then(b.meta.score.total_cmp(&a.meta.score)).then(b.nodes.len().cmp(&a.nodes.len()))
 });
 for (i,f) in relevant.iter_mut().enumerate() {f.meta.rank=i+1;f.meta.nodes=f.nodes.len();}
 all.retain(|f|f.meta.score<floor&&!relevant.iter().any(|r|r.path==f.path));all.sort_by(|a,b|b.meta.score.total_cmp(&a.meta.score));
 if let Some(e)=project.graph().take_error() {return Err(e.to_string());}
 Ok(RankedExplore{files:relevant,peripheral:all,grouped,past_low_value,past_floor,score_floor:floor,max_graph,gate_applied})
}
