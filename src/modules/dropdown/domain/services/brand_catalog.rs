//! The curated brand table: which icon in `ICON_NAMES` stands for a command.

/// Command → icon name. Curated by hand: a command and a logo sharing a name is no proof they are the same product.
const BRANDS: &[(&str, &str)] = &[
    ("adb", "android"),
    ("agent", "cursor"),
    ("amplify", "aws"),
    ("ampx", "aws"),
    ("ansible", "ansible"),
    ("ansible-config", "ansible"),
    ("ansible-doc", "ansible"),
    ("ansible-galaxy", "ansible"),
    ("ansible-lint", "ansible"),
    ("ansible-playbook", "ansible"),
    ("argo", "argo"),
    ("asar", "electron"),
    ("asciinema", "asciinema"),
    ("astro", "astro"),
    ("autocannon", "autocannon"),
    ("aws", "aws"),
    ("az", "azure"),
    ("babel", "babel"),
    ("bat", "bat"),
    ("bazel", "bazel"),
    ("biome", "biome"),
    ("bit", "bit"),
    ("black", "black"),
    ("brew", "homebrew"),
    ("bun", "bun"),
    ("bunx", "bun"),
    ("capacitor", "capacitor"),
    ("cargo", "rust"),
    ("cdk", "aws"),
    ("circleci", "circleci"),
    ("claude", "claude"),
    ("clojure", "clojure"),
    ("cloudflared", "cloudflare"),
    ("cmake", "cmake"),
    ("coda", "coda"),
    ("codesign", "apple"),
    ("create-completion-spec", "fig"),
    ("create-expo-app", "expo"),
    ("create-next-app", "nextdotjs"),
    ("create-nx-workspace", "nx"),
    ("create-react-router", "reactrouter"),
    ("create-vite", "vite"),
    ("curl", "curl"),
    ("cursor-agent", "cursor"),
    ("dapr", "dapr"),
    ("dart", "dart"),
    ("dcli", "dashlane"),
    ("django-admin", "django"),
    ("docker", "docker"),
    ("docker-compose", "docker"),
    ("dotnet", "dotnet"),
    ("eas", "expo"),
    ("eb", "aws"),
    ("electron", "electron"),
    ("eleventy", "eleventy"),
    ("elm", "elm"),
    ("esbuild", "esbuild"),
    ("eslint", "eslint"),
    ("expo", "expo"),
    ("fastlane", "fastlane"),
    ("fastly", "fastly"),
    ("ffmpeg", "ffmpeg"),
    ("fig", "fig"),
    ("firebase", "firebase"),
    ("gatsby", "gatsby"),
    ("gcloud", "gcloud"),
    ("gem", "rubygems"),
    ("gh", "github"),
    ("git", "git"),
    ("github", "github"),
    ("glab", "gitlab"),
    ("go", "go"),
    ("goland", "goland"),
    ("gradle", "gradle"),
    ("gt", "graphite"),
    ("hasura", "hasura"),
    ("helm", "helm"),
    ("herd", "laravel"),
    ("heroku", "heroku"),
    ("hexo", "hexo"),
    ("htop", "htop"),
    ("http", "httpie"),
    ("https", "httpie"),
    ("hugo", "hugo"),
    ("hx", "helix"),
    ("hyper", "hyper"),
    ("infracost", "infracost"),
    ("ionic", "ionic"),
    ("jest", "jest"),
    ("julia", "julia"),
    ("jupyter", "jupyter"),
    ("just", "just"),
    ("k6", "k6"),
    ("kind", "kubernetes"),
    ("knex", "knexdotjs"),
    ("kubecolor", "kubernetes"),
    ("kubectl", "kubernetes"),
    ("kubectx", "kubernetes"),
    ("kubens", "kubernetes"),
    ("laravel", "laravel"),
    ("lerna", "lerna"),
    ("locust", "locust"),
    ("meteor", "meteor"),
    ("micro", "microeditor"),
    ("minikube", "kubernetes"),
    ("molecule", "ansible"),
    ("mongocli", "mongodb"),
    ("mongoimport", "mongodb"),
    ("mongosh", "mongodb"),
    ("nativescript", "nativescript"),
    ("nest", "nestjs"),
    ("netlify", "netlify"),
    ("next", "nextdotjs"),
    ("nextflow", "nextflow"),
    ("ngrok", "ngrok"),
    ("nhost", "nhost"),
    ("nocorrect", "zsh"),
    ("node", "nodedotjs"),
    ("noglob", "zsh"),
    ("npm", "npm"),
    ("npx", "npm"),
    ("ns", "nativescript"),
    ("nuxi", "nuxt"),
    ("nuxt", "nuxt"),
    ("nvm", "nvm"),
    ("nx", "nx"),
    ("okteto", "okteto"),
    ("ollama", "ollama"),
    ("opencode", "opencode"),
    ("oxlint", "oxc"),
    ("pi", "pi"),
    ("pipx", "pipx"),
    ("pm2", "pm2"),
    ("pnpm", "pnpm"),
    ("pnpx", "pnpm"),
    ("pocketbase", "pocketbase"),
    ("podman", "podman"),
    ("poetry", "poetry"),
    ("pre-commit", "precommit"),
    ("prettier", "prettier"),
    ("prisma", "prisma"),
    ("pytest", "pytest"),
    ("railway", "railway"),
    ("rancher", "rancher"),
    ("rclone", "rclone"),
    ("remix", "remix"),
    ("rich", "rich"),
    ("rollup", "rollupdotjs"),
    ("ruff", "ruff"),
    ("rustc", "rust"),
    ("rustup", "rust"),
    ("sam", "aws"),
    ("sequelize", "sequelize"),
    ("serverless", "serverless"),
    ("shadcn", "shadcnui"),
    ("simctl", "apple"),
    ("sls", "serverless"),
    ("speedtest", "speedtest"),
    ("spring", "spring"),
    ("sqlite3", "sqlite"),
    ("stencil", "stencil"),
    ("streamlit", "streamlit"),
    ("stripe", "stripe"),
    ("subl", "sublimetext"),
    ("supabase", "supabase"),
    ("surreal", "surrealdb"),
    ("swc", "swc"),
    ("swift", "swift"),
    ("symfony", "symfony"),
    ("tailscale", "tailscale"),
    ("tailwindcss", "tailwindcss"),
    ("terraform", "terraform"),
    ("tmux", "tmux"),
    ("tofu", "opentofu"),
    ("ts-node", "tsnode"),
    ("tsc", "typescript"),
    ("typst", "typst"),
    ("uv", "uv"),
    ("valet", "laravel"),
    ("vapor", "vapor"),
    ("vercel", "vercel"),
    ("vim", "vim"),
    ("vite", "vite"),
    ("vtex", "vtex"),
    ("wezterm", "wezterm"),
    ("wrangler", "cloudflare"),
    ("xcode-select", "apple"),
    ("xcodebuild", "apple"),
    ("xcrun", "apple"),
    ("yarn", "yarn"),
    ("zed", "zedindustries"),
    ("zsh", "zsh"),
];

/// The icon of `command`'s brand, if the table has one.
pub(crate) fn brand_icon(command: &str) -> Option<&'static str> {
    BRANDS
        .iter()
        .find(|(name, _)| *name == command)
        .map(|(_, icon)| *icon)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::dropdown::domain::value_objects::icon_id::ICON_NAMES;

    #[test]
    fn should_name_the_git_icon_as_the_brand_of_git() {
        let brand = brand_icon("git");

        assert_eq!(brand, Some("git"));
    }

    #[test]
    fn should_give_several_commands_of_one_product_the_same_brand() {
        let commands = ["kubectl", "kubectx", "kubens"];

        let brands = commands.map(brand_icon);

        assert_eq!(brands, [Some("kubernetes"); 3]);
    }

    #[test]
    fn should_map_the_commands_of_the_brands_that_already_have_an_icon() {
        let expected = [
            ("docker", "docker"),
            ("docker-compose", "docker"),
            ("npm", "npm"),
            ("npx", "npm"),
            ("yarn", "yarn"),
            ("gcloud", "gcloud"),
            ("aws", "aws"),
            ("az", "azure"),
            ("gh", "github"),
            ("glab", "gitlab"),
            ("gradle", "gradle"),
            ("firebase", "firebase"),
            ("heroku", "heroku"),
            ("netlify", "netlify"),
            ("vercel", "vercel"),
            ("adb", "android"),
            ("okteto", "okteto"),
            ("xcrun", "apple"),
            ("xcodebuild", "apple"),
        ];

        let missing: Vec<_> = expected
            .iter()
            .filter(|(command, icon)| brand_icon(command) != Some(icon))
            .collect();

        assert_eq!(missing, Vec::<&(&str, &str)>::new());
    }

    #[test]
    fn should_give_node_the_nodejs_logo_not_the_graph_node_icon_named_node() {
        let brand = brand_icon("node");

        assert_eq!(brand, Some("nodedotjs"));
    }

    #[test]
    fn should_give_pnpm_its_brand() {
        let brand = brand_icon("pnpm");

        assert_eq!(brand, Some("pnpm"));
    }

    #[test]
    fn should_map_the_commands_of_the_brands_drawn_from_simple_icons() {
        let expected = [
            ("ansible", "ansible"),
            ("argo", "argo"),
            ("asciinema", "asciinema"),
            ("astro", "astro"),
            ("autocannon", "autocannon"),
            ("babel", "babel"),
            ("bat", "bat"),
            ("bazel", "bazel"),
            ("bit", "bit"),
            ("black", "black"),
            ("bun", "bun"),
            ("capacitor", "capacitor"),
            ("circleci", "circleci"),
            ("claude", "claude"),
            ("clojure", "clojure"),
            ("cmake", "cmake"),
            ("coda", "coda"),
            ("curl", "curl"),
            ("dapr", "dapr"),
            ("dart", "dart"),
            ("dotnet", "dotnet"),
            ("electron", "electron"),
            ("eleventy", "eleventy"),
            ("elm", "elm"),
            ("esbuild", "esbuild"),
            ("eslint", "eslint"),
            ("expo", "expo"),
            ("fastlane", "fastlane"),
            ("fastly", "fastly"),
            ("ffmpeg", "ffmpeg"),
            ("fig", "fig"),
            ("gatsby", "gatsby"),
            ("hasura", "hasura"),
            ("helm", "helm"),
            ("hexo", "hexo"),
            ("htop", "htop"),
            ("hugo", "hugo"),
            ("hyper", "hyper"),
            ("infracost", "infracost"),
            ("ionic", "ionic"),
            ("jest", "jest"),
            ("julia", "julia"),
            ("jupyter", "jupyter"),
            ("just", "just"),
            ("k6", "k6"),
            ("laravel", "laravel"),
            ("lerna", "lerna"),
            ("locust", "locust"),
            ("meteor", "meteor"),
            ("nativescript", "nativescript"),
            ("nextflow", "nextflow"),
            ("ngrok", "ngrok"),
            ("nhost", "nhost"),
            ("nuxt", "nuxt"),
            ("nvm", "nvm"),
            ("nx", "nx"),
            ("ollama", "ollama"),
            ("opencode", "opencode"),
            ("pi", "pi"),
            ("pipx", "pipx"),
            ("pm2", "pm2"),
            ("pocketbase", "pocketbase"),
            ("podman", "podman"),
            ("poetry", "poetry"),
            ("prettier", "prettier"),
            ("prisma", "prisma"),
            ("pytest", "pytest"),
            ("railway", "railway"),
            ("rancher", "rancher"),
            ("rclone", "rclone"),
            ("remix", "remix"),
            ("rich", "rich"),
            ("ruff", "ruff"),
            ("sequelize", "sequelize"),
            ("serverless", "serverless"),
            ("speedtest", "speedtest"),
            ("spring", "spring"),
            ("stencil", "stencil"),
            ("streamlit", "streamlit"),
            ("stripe", "stripe"),
            ("supabase", "supabase"),
            ("swc", "swc"),
            ("tailscale", "tailscale"),
            ("tailwindcss", "tailwindcss"),
            ("tmux", "tmux"),
            ("typst", "typst"),
            ("uv", "uv"),
            ("vapor", "vapor"),
            ("vim", "vim"),
            ("vite", "vite"),
            ("vtex", "vtex"),
            ("wezterm", "wezterm"),
            ("zsh", "zsh"),
            ("pnpx", "pnpm"),
            ("bunx", "bun"),
            ("brew", "homebrew"),
            ("tofu", "opentofu"),
            ("tsc", "typescript"),
            ("nuxi", "nuxt"),
            ("github", "github"),
            ("kubecolor", "kubernetes"),
            ("xcode-select", "apple"),
            ("simctl", "apple"),
            ("cargo", "rust"),
            ("rustc", "rust"),
            ("rustup", "rust"),
            ("wrangler", "cloudflare"),
            ("cloudflared", "cloudflare"),
            ("go", "go"),
            ("goland", "goland"),
            ("swift", "swift"),
            ("symfony", "symfony"),
            ("terraform", "terraform"),
            ("mongocli", "mongodb"),
            ("mongosh", "mongodb"),
            ("mongoimport", "mongodb"),
            ("next", "nextdotjs"),
            ("create-next-app", "nextdotjs"),
        ];

        let missing: Vec<_> = expected
            .iter()
            .filter(|(command, icon)| brand_icon(command) != Some(icon))
            .collect();

        assert_eq!(missing, Vec::<&(&str, &str)>::new());
    }

    #[test]
    fn should_give_official_tools_named_unlike_their_brand_the_icon_already_drawn_for_it() {
        let expected = [
            ("create-completion-spec", "fig"),
            ("amplify", "aws"),
            ("ampx", "aws"),
            ("cdk", "aws"),
            ("eb", "aws"),
            ("sam", "aws"),
            ("ansible-config", "ansible"),
            ("ansible-doc", "ansible"),
            ("ansible-galaxy", "ansible"),
            ("ansible-lint", "ansible"),
            ("ansible-playbook", "ansible"),
            ("molecule", "ansible"),
            ("asar", "electron"),
            ("codesign", "apple"),
            ("create-expo-app", "expo"),
            ("eas", "expo"),
            ("create-nx-workspace", "nx"),
            ("create-vite", "vite"),
            ("kind", "kubernetes"),
            ("minikube", "kubernetes"),
            ("herd", "laravel"),
            ("valet", "laravel"),
            ("ns", "nativescript"),
            ("sls", "serverless"),
            ("nocorrect", "zsh"),
            ("noglob", "zsh"),
        ];

        let missing: Vec<_> = expected
            .iter()
            .filter(|(command, icon)| brand_icon(command) != Some(icon))
            .collect();

        assert_eq!(missing, Vec::<&(&str, &str)>::new());
    }

    #[test]
    fn should_map_the_official_tools_of_the_brands_added_from_simple_icons() {
        let expected = [
            ("agent", "cursor"),
            ("cursor-agent", "cursor"),
            ("biome", "biome"),
            ("dcli", "dashlane"),
            ("django-admin", "django"),
            ("gt", "graphite"),
            ("hx", "helix"),
            ("http", "httpie"),
            ("https", "httpie"),
            ("knex", "knexdotjs"),
            ("micro", "microeditor"),
            ("nest", "nestjs"),
            ("oxlint", "oxc"),
            ("pre-commit", "precommit"),
            ("create-react-router", "reactrouter"),
            ("rollup", "rollupdotjs"),
            ("gem", "rubygems"),
            ("shadcn", "shadcnui"),
            ("sqlite3", "sqlite"),
            ("subl", "sublimetext"),
            ("surreal", "surrealdb"),
            ("ts-node", "tsnode"),
            ("zed", "zedindustries"),
        ];

        let missing: Vec<_> = expected
            .iter()
            .filter(|(command, icon)| brand_icon(command) != Some(icon))
            .collect();

        assert_eq!(missing, Vec::<&(&str, &str)>::new());
    }

    #[test]
    fn should_give_no_brand_to_commands_named_like_another_product() {
        let namesakes = ["less", "man", "make", "nano", "hermes", "task", "dotenv"];

        let branded: Vec<_> = namesakes
            .into_iter()
            .filter(|command| brand_icon(command).is_some())
            .collect();

        assert_eq!(branded, Vec::<&str>::new());
    }

    #[test]
    fn should_give_no_brand_to_commands_whose_logo_licence_does_not_allow_it() {
        let restricted = [
            "nvim", "fish", "kitty", "rubocop", "webpack", "quasar", "php", "zig", "r", "pandoc",
            "sidekiq", "ruby", "pod", "mvn", "deno", "exercism", "bash", "java", "javac", "sanity",
            "typeorm", "v",
        ];

        let branded: Vec<_> = restricted
            .into_iter()
            .filter(|command| brand_icon(command).is_some())
            .collect();

        assert_eq!(branded, Vec::<&str>::new());
    }

    #[test]
    fn should_give_no_brand_to_commands_whose_brand_guidelines_do_not_allow_it() {
        let restricted = [
            "appwrite",
            "elixir",
            "mix",
            "iex",
            "firefox",
            "flutter",
            "fly",
            "flyctl",
            "mysql",
            "nginx",
            "okta",
            "psql",
            "pg_dump",
            "createdb",
            "pulumi",
            "python",
            "python3",
            "pip",
            "pip3",
            "clion",
            "phpstorm",
            "pycharm",
            "rubymine",
            "webstorm",
            "shopify",
            "spotify",
            "vault",
            "trivy",
            "turbo",
            "zapier",
            "zapier-platform",
        ];

        let branded: Vec<_> = restricted
            .into_iter()
            .filter(|command| brand_icon(command).is_some())
            .collect();

        assert_eq!(branded, Vec::<&str>::new());
    }

    #[test]
    fn should_give_no_brand_to_official_tools_whose_owner_refuses_a_row_icon() {
        let restricted = [
            "cf",
            "bosh",
            "kotlinc",
            "idea",
            "doctl",
            "op",
            "bw",
            "bwdc",
            "bws",
            "lpass",
            "wp",
            "rails",
            "redwood",
            "create-redwood-app",
            "tkn",
            "pro",
            "do-release-upgrade",
            "vultr-cli",
            "arduino-cli",
            "mkinitcpio",
            "ykman",
            "conda",
            "clang",
            "clang++",
            "c++",
            "newman",
            "pscale",
            "react-native",
            "svn",
            "hb-service",
        ];

        let branded: Vec<_> = restricted
            .into_iter()
            .filter(|command| brand_icon(command).is_some())
            .collect();

        assert_eq!(branded, Vec::<&str>::new());
    }

    #[test]
    fn should_give_no_brand_to_a_tool_whose_logo_is_unreadable_at_32_pixels() {
        let brand = brand_icon("composer");

        assert_eq!(brand, None);
    }

    #[test]
    fn should_name_only_icons_that_exist() {
        let unknown: Vec<_> = BRANDS
            .iter()
            .filter(|(_, icon)| !ICON_NAMES.contains(icon))
            .collect();

        assert_eq!(unknown, Vec::<&(&str, &str)>::new());
    }
}
