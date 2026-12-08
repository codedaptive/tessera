//! Confidence of framework resolutions through extraction and a real store.

use super::{check, edges_to, Row};
use crate::frameworks_support::store_run_with_refs;
use crate::support::store_index::StoreIndex;
use ::resolve::frameworks::{extract_frameworks, FrameworkRegistry};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

#[test]
fn zit_confidence_frameworks() {
    let rows: &[Row] = &[
        Row {
            method: "Framework", case: "Astro page component", value: 0.95, by: "framework",
            fork: "fw/page-component.ts:43", rust: "r/frameworks/astro/resolve_page_component.rs:10,26",
            files: &[("package.json", r#"{"dependencies":{"astro":"4.0.0"}}"#), ("src/pages/index.astro", "---\nconst title = 'Home';\n---\n<h1>{title}</h1>\n")],
            from: "src/pages/index.astro", target: "src/pages/index.astro::index", imports: false,
        },
        Row {
            method: "Framework", case: "Spring route handler", value: 0.95, by: "framework",
            fork: "fw/java.ts:67", rust: "r/frameworks/spring/resolve_spring.rs:14",
            files: &[("build.gradle", "plugins { id 'org.springframework.boot' version '3.2.0' }\n"), ("src/main/java/demo/OwnerController.java", "package demo;\n@RestController\n@RequestMapping(\"/owners\")\npublic class OwnerController {\n    @GetMapping(\"/{id}\")\n    public String show() { return \"owner\"; }\n}\n")],
            from: "src/main/java/demo/OwnerController.java", target: "demo::OwnerController::show", imports: false,
        },
        Row {
            method: "Framework", case: "Vapor route handler", value: 0.9, by: "framework",
            fork: "fw/swift.ts:213", rust: "r/frameworks/swift/resolve_vapor.rs:27",
            files: &[("Sources/App/routes.swift", "import Vapor\nfunc routes(_ app: Application) throws {\n    app.get(\"hello\", use: hello)\n}\nfunc hello(req: Request) -> String { \"hi\" }\n")],
            from: "Sources/App/routes.swift", target: "hello", imports: false,
        },
        Row {
            method: "Framework", case: "SvelteKit navigation", value: 0.95, by: "framework",
            fork: "fw/sveltekit-router.ts:175", rust: "r/frameworks/sveltekit_router/resolve_sveltekit_navigation.rs:53",
            files: &[("package.json", r#"{"devDependencies":{"@sveltejs/kit":"^2.0.0","svelte":"^5.0.0"}}"#), ("src/routes/login/+page.svelte", "<h1>Login</h1>\n"), ("src/lib/nav.js", "import { goto } from '$app/navigation';\nexport function leave() { goto('/login'); }\n")],
            from: "src/lib/nav.js", target: "src/routes/login/+page.svelte::route:/login", imports: false,
        },
        Row {
            method: "Framework", case: "Vue route component", value: 0.95, by: "framework",
            fork: "fw/vue-router.ts:497", rust: "r/frameworks/vue_router/resolve_vue_router.rs:29",
            files: &[("package.json", r#"{"dependencies":{"vue":"3","vue-router":"4"}}"#), ("src/router/index.js", "import { createRouter, createWebHistory } from 'vue-router';\nconst router = createRouter({ history: createWebHistory(), routes: [\n  { name: 'home', path: '/', component: () => import('@/views/Home') }\n] });\n"), ("src/views/Home.vue", "<template><div>Home</div></template>\n<script setup>\nconst x = 1;\n</script>\n")],
            from: "src/router/index.js", target: "src/views/Home.vue::Home", imports: false,
        },
        Row {
            method: "Framework", case: "Vue named navigation", value: 0.95, by: "framework",
            fork: "fw/vue-router.ts:520", rust: "r/frameworks/vue_router/resolve_vue_navigation.rs:42",
            files: &[("package.json", r#"{"dependencies":{"vue":"3","vue-router":"4"}}"#), ("src/router/index.js", "import { createRouter, createWebHistory } from 'vue-router';\nconst router = createRouter({ history: createWebHistory(), routes: [\n  { name: 'home', path: '/', component: () => import('@/views/Home') }\n] });\n"), ("src/views/Home.vue", "<template><div>Home</div></template>\n<script setup>\nimport { useRouter } from 'vue-router';\nconst router = useRouter();\nfunction goTo() { router.push({ name: 'home' }); }\n</script>\n")],
            from: "src/views/Home.vue", target: "src/router/index.js::route:/", imports: false,
        },
        Row {
            method: "Framework", case: "Rust handler convention", value: 0.8, by: "framework",
            fork: "fw/rust.ts:41", rust: "r/frameworks/rust/resolve_rust.rs:21,35",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"), ("src/main.rs", "#[cfg(unix)]\nasync fn list_handler() {}\n#[cfg(windows)]\nasync fn list_handler() {}\nfn main() {\n    Router::new().route(\"/users\", get(list_handler));\n}\n")],
            from: "src/main.rs", target: "list_handler", imports: false,
        },
        Row {
            method: "Framework", case: "Spring unique config key", value: 0.9, by: "framework",
            fork: "fw/java.ts:119", rust: "r/frameworks/spring/resolve_config_key.rs:39",
            files: &[("build.gradle", "plugins { id 'org.springframework.boot' version '3.2.0' }\n"), ("src/main/java/demo/DatabaseConfig.java", "package demo;\npublic class DatabaseConfig {\n    @Value(\"${spring.datasource.url}\")\n    private String url;\n}\n"), ("src/main/resources/application.properties", "spring.datasource.url=jdbc:example\n")],
            from: "src/main/java/demo/DatabaseConfig.java", target: "spring.datasource.url", imports: false,
        },
        Row {
            method: "Framework", case: "Spring config prefix", value: 0.85, by: "framework",
            fork: "fw/java.ts:88", rust: "r/frameworks/spring/resolve_config_prefix.rs:18",
            files: &[("build.gradle", "plugins { id 'org.springframework.boot' version '3.2.0' }\n"), ("src/main/java/demo/DatabaseConfig.java", "package demo;\n@ConfigurationProperties(prefix = \"spring.datasource\")\npublic class DatabaseConfig {}\n"), ("src/main/resources/application.properties", "spring.datasource.url=jdbc:example\n")],
            from: "src/main/java/demo/DatabaseConfig.java", target: "spring.datasource.url", imports: false,
        },
        Row {
            method: "Framework", case: "CICS transaction id", value: 0.85, by: "framework",
            fork: "fw/cics.ts:88", rust: "r/frameworks/cics/cics_framework.rs:45",
            files: &[("src/DEST.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. DEST.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-TRANID PIC X(04) VALUE 'CC00'.\n       PROCEDURE DIVISION.\n       P1.\n           STOP RUN.\n"), ("src/CALLER.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CALLER.\n       PROCEDURE DIVISION.\n       P1.\n           EXEC CICS RETURN TRANSID('CC00') END-EXEC.\n")],
            from: "src/CALLER.cbl", target: "DEST", imports: false,
        },
        Row {
            method: "Framework", case: "Terraform same directory variable", value: 0.95, by: "framework",
            fork: "fw/terraform.ts:79", rust: "r/frameworks/terraform/resolve_terraform.rs:20",
            files: &[("infra/vars.tf", "variable \"region\" {\n  type = string\n}\n"), ("infra/main.tf", "output \"selected\" {\n  value = var.region\n}\n")],
            from: "infra/main.tf", target: "var.region", imports: false,
        },
        Row {
            method: "Framework", case: "Terraform tfvars ancestor variable", value: 0.9, by: "framework",
            fork: "fw/terraform.ts:90", rust: "r/frameworks/terraform/resolve_terraform.rs:25",
            files: &[("infra/vars.tf", "variable \"region\" {\n  type = string\n}\n"), ("infra/env/prod.tfvars", "region = \"west\"\n")],
            from: "infra/env/prod.tfvars", target: "var.region", imports: false,
        },
        Row {
            method: "Framework", case: "Terraform scoped module entry", value: 0.95, by: "framework",
            fork: "fw/terraform.ts:202", rust: "r/frameworks/terraform/resolve_scoped_module_ref.rs:54",
            files: &[("infra/app/main.tf", "module \"network\" {\n  source = \"../network\"\n}\n"), ("infra/network/main.tf", "variable \"region\" {\n  type = string\n}\n")],
            from: "infra/app/main.tf", target: "infra/network/main.tf", imports: false,
        },
        Row {
            method: "Framework", case: "ASP.NET controller", value: 0.85, by: "framework",
            fork: "fw/csharp.ts:80", rust: "r/frameworks/aspnet/resolve_aspnet.rs:32",
            files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Controllers/ShopController.cs", "public class ShopController {}\n"), ("App/Other1/ShopController.cs", "public class ShopController {}\n"), ("App/Other2/ShopController.cs", "public class ShopController {}\n"), ("App/Pages/Index.razor", "<ShopController />\n")],
            from: "App/Pages/Index.razor", target: "ShopController", imports: false,
        },
        Row {
            method: "Framework", case: "ASP.NET service", value: 0.85, by: "framework",
            fork: "fw/csharp.ts:93", rust: "r/frameworks/aspnet/resolve_aspnet.rs:33",
            files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Services/ShopService.cs", "public class ShopService {}\n"), ("App/Other1/ShopService.cs", "public class ShopService {}\n"), ("App/Other2/ShopService.cs", "public class ShopService {}\n"), ("App/Pages/Index.razor", "<ShopService />\n")],
            from: "App/Pages/Index.razor", target: "ShopService", imports: false,
        },
        Row {
            method: "Framework", case: "ASP.NET I-prefix interface", value: 0.85, by: "framework",
            fork: "fw/csharp.ts:93", rust: "r/frameworks/aspnet/resolve_aspnet.rs:33",
            files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Services/IShop.cs", "public interface IShop {}\n"), ("App/Other1/IShop.cs", "public interface IShop {}\n"), ("App/Other2/IShop.cs", "public interface IShop {}\n"), ("App/Pages/Index.razor", "<IShop />\n")],
            from: "App/Pages/Index.razor", target: "IShop", imports: false,
        },
        Row {
            method: "Framework", case: "ASP.NET repository", value: 0.85, by: "framework",
            fork: "fw/csharp.ts:106", rust: "r/frameworks/aspnet/resolve_aspnet.rs:34",
            files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Repositories/ShopRepository.cs", "public class ShopRepository {}\n"), ("App/Other1/ShopRepository.cs", "public class ShopRepository {}\n"), ("App/Other2/ShopRepository.cs", "public class ShopRepository {}\n"), ("App/Pages/Index.razor", "<ShopRepository />\n")],
            from: "App/Pages/Index.razor", target: "ShopRepository", imports: false,
        },
        Row {
            method: "Framework", case: "ASP.NET model", value: 0.7, by: "framework",
            fork: "fw/csharp.ts:119", rust: "r/frameworks/aspnet/resolve_aspnet.rs:35",
            files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/Models/Shop.cs", "public class Shop {}\n"), ("App/Other1/Shop.cs", "public class Shop {}\n"), ("App/Other2/Shop.cs", "public class Shop {}\n"), ("App/Pages/Index.razor", "<Shop />\n")],
            from: "App/Pages/Index.razor", target: "Shop", imports: false,
        },
        Row {
            method: "Framework", case: "ASP.NET ViewModel with digit", value: 0.8, by: "framework",
            fork: "fw/csharp.ts:132", rust: "r/frameworks/aspnet/resolve_aspnet.rs:36",
            files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/ViewModels/Shop2ViewModel.cs", "public class Shop2ViewModel {}\n"), ("App/Other1/Shop2ViewModel.cs", "public class Shop2ViewModel {}\n"), ("App/Other2/Shop2ViewModel.cs", "public class Shop2ViewModel {}\n"), ("App/Pages/Index.razor", "<Shop2ViewModel />\n")],
            from: "App/Pages/Index.razor", target: "Shop2ViewModel", imports: false,
        },
        Row {
            method: "Framework", case: "ASP.NET Dto with digit", value: 0.8, by: "framework",
            fork: "fw/csharp.ts:132", rust: "r/frameworks/aspnet/resolve_aspnet.rs:36",
            files: &[("App/Program.cs", "var app = WebApplication.CreateBuilder(args);\n"), ("App/DTOs/Shop2Dto.cs", "public class Shop2Dto {}\n"), ("App/Other1/Shop2Dto.cs", "public class Shop2Dto {}\n"), ("App/Other2/Shop2Dto.cs", "public class Shop2Dto {}\n"), ("App/Pages/Index.razor", "<Shop2Dto />\n")],
            from: "App/Pages/Index.razor", target: "Shop2Dto", imports: false,
        },
    ];
    check(rows, |row| {
        // The shared store fixture's kernel extractor cannot parse these languages. Feed it their real extraction
        // and framework contributions through its indexed-node and reference inputs instead.
        let mut ctx = MemoryContext::default();
        for (path, content) in row.files {
            ctx.add_file(path, content);
        }
        let mut hand = Vec::new();
        let mut refs = Vec::new();
        let mut sources = Vec::new();
        for &(path, content) in row.files {
            let language = ::source_files::detect_language(path, Some(content), None, None);
            if !matches!(
                language,
                Language::Astro
                    | Language::Svelte
                    | Language::Vue
                    | Language::Razor
                    | Language::Properties
                    | Language::Yaml
                    | Language::Terraform
                    | Language::Cobol
            ) {
                sources.push((path, content));
                continue;
            }
            let found = ::extract::extract_language_source(path, content, language)
                .expect("extract non-kernel source");
            for node in &found.nodes {
                ctx.add_node(node.clone());
            }
            for mut reference in found.unresolved_references {
                reference.file_path.get_or_insert_with(|| path.to_string());
                reference.language.get_or_insert(language);
                refs.push(UnresolvedRef::from_reference(&reference, &ctx));
            }
            hand.push((path, content, language, found.nodes));
        }
        let detected = FrameworkRegistry::default().detect(&ctx);
        for (path, content, language, nodes) in &mut hand {
            let found = extract_frameworks(path, content, *language, &detected);
            nodes.extend(found.nodes);
            refs.extend(found.references);
        }
        let run = store_run_with_refs(&sources, &hand, &refs);
        let index = StoreIndex {
            nodes: run.nodes,
            edges: run.edges,
            outcome: Default::default(),
        };
        edges_to(&index, row.from, row.target)
    });
}
