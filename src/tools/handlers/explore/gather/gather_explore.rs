//! Path pinning, context retrieval and focus-safe named seeding for one explore call.
use std::collections::{HashSet,HashMap};
use crate::shared::NodeKind;
use crate::tools::{project::IndexedProject,graph::{reader::GraphReader,traversal::{Subgraph,GraphTraverser},cobol_copybooks::find_named_copybooks},handlers::{focus::in_focus,symbols::find_all_symbols},explore::{context::{find_relevant_context,FindRelevantContextOptions},session::ExploreLineRange},search::paths::{extract_query_paths,QueryPathOptions}};
use super::{ExploreGather,normalize_query_spelling,seed_explore_names,explore_file_exists};
pub(crate) fn gather_explore(project:&IndexedProject,raw_query:&str,max_files:usize,prefixes:Option<&[String]>)->Result<ExploreGather,String> {
 let paths=project.graph().all_files().into_iter().map(|f|f.path).collect::<Vec<_>>();
 let path_error=std::cell::RefCell::new(None);
 let exists=|rel:&str|match explore_file_exists(project,rel) {Ok(found)=>found,Err(error)=>{path_error.borrow_mut().get_or_insert(error);false}};
 let symbols=|name:&str|find_all_symbols(project,name).nodes.into_iter().filter(|n|!matches!(n.kind,NodeKind::Import|NodeKind::Export|NodeKind::File)).map(|n|n.file_path).collect::<Vec<_>>();
 let pins=extract_query_paths(raw_query,&paths,&QueryPathOptions{max_pins:Some(max_files),exists_on_disk:Some(&exists),symbol_files:Some(&symbols),..Default::default()});
 if let Some(error)=path_error.into_inner() {return Err(error);}
 let query=normalize_query_spelling(raw_query)?;let match_query=normalize_query_spelling(&pins.stripped_query)?;
 let found=find_relevant_context(project,&match_query,&FindRelevantContextOptions{search_limit:8,traversal_depth:3,max_nodes:200,min_score:0.2,..Default::default()})?;
 let mut g=ExploreGather{query,match_query,subgraph:found.subgraph,pinned:pins.pinned_files,unresolved_paths:pins.unresolved_path_spans,anchors:pins.line_anchors,anchor_spans:HashMap::new(),set_aside_note:String::new(),exact_ids:HashSet::new(),named_ids:HashSet::new(),tier_ids:HashSet::new(),tier_order:Vec::new(),named_type_files:HashSet::new(),glue_ids:HashSet::new(),unresolved_names:Vec::new(),focus_dropped:false,low_confidence:found.low_confidence};
 let before=g.pinned.len();g.pinned.retain(|p|in_focus(p,prefixes));g.focus_dropped|=g.pinned.len()<before;g.anchors.retain(|a|in_focus(&a.file,prefixes));
 for aside in pins.set_aside_matches {let files=aside.files.into_iter().filter(|p|in_focus(p,prefixes)).collect::<Vec<_>>();if files.is_empty() {continue;}let which=if files.len()<=2 {files.iter().map(|p|format!("`{p}`")).collect::<Vec<_>>().join(", ")} else {format!("{} other `{}` files",files.len(),aside.span)};g.set_aside_note.push_str(&format!(" Not pinned: {which}, which define{} none of the named symbols.",if files.len()==1 {"s"} else {""}));}
 for cb in find_named_copybooks(project.graph(),&g.match_query) {for file in cb.files {if g.pinned.len()>=max_files {break;}if in_focus(&file.file_path,prefixes)&&!g.pinned.contains(&file.file_path) {g.pinned.push(file.file_path);}}}
 for path in &g.pinned {for n in project.graph().nodes_by_file(path).into_iter().filter(|n|!matches!(n.kind,NodeKind::File|NodeKind::Import|NodeKind::Export)).take(300) {g.subgraph.insert(n);}}
 for anchor in &g.anchors {
  let mut enclosing=project.graph().nodes_by_file(&anchor.file).into_iter().filter(|n|matches!(n.kind,NodeKind::Function|NodeKind::Method|NodeKind::Component)&&n.start_line<=anchor.start&&n.end_line>=anchor.start).collect::<Vec<_>>();enclosing.sort_by_key(|n|n.end_line-n.start_line);
  if anchor.start==anchor.end {if let Some(n)=enclosing.first() {g.exact_ids.insert(n.id.clone());g.subgraph.insert(n.clone());continue;}}
  let span=if anchor.start==anchor.end {ExploreLineRange{start:anchor.start.saturating_sub(15).max(1),end:anchor.end.saturating_add(15)}} else {ExploreLineRange{start:anchor.start,end:anchor.end}};g.anchor_spans.entry(anchor.file.clone()).or_default().push(span);
 }
 let mut inside=Subgraph::default();for n in g.subgraph.nodes() {if in_focus(&n.file_path,prefixes) {inside.insert(n.clone());} else {g.focus_dropped=true;}}
 inside.roots=g.subgraph.roots.iter().filter(|id|inside.contains(id)).cloned().collect();inside.edges=g.subgraph.edges.iter().filter(|e|inside.contains(&e.source)&&inside.contains(&e.target)).cloned().collect();g.subgraph=inside;
 let files=g.subgraph.nodes().iter().map(|n|n.file_path.clone()).collect::<HashSet<_>>();let roots=g.subgraph.roots.clone();let traverser=GraphTraverser::new(project.graph());
 for root in roots {for hit in traverser.get_callers(&root,1).into_iter().chain(traverser.get_callees(&root,1)) {if g.glue_ids.len()>=60 {break;}if !g.subgraph.contains(&hit.node.id)&&files.contains(&hit.node.file_path) {g.glue_ids.insert(hit.node.id.clone());g.subgraph.insert(hit.node);}}}
 seed_explore_names(project,&mut g,prefixes)?;
 if let Some(e)=project.graph().take_error() {return Err(e.to_string());}Ok(g)
}
