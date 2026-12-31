mod bindings;

use std::fs;

use anyhow::{bail, Context, Result};
use camino::{Utf8Path, Utf8PathBuf};
use clap::Parser;
use uniffi_bindgen::{
    macro_metadata, BindgenLoader, BindgenPaths, BindgenPathsLayer, BindingGenerator, Component,
    GenerationSettings, GlobalConfig,
};

use bindings::cpp::{gen_cpp, CppBindingGenerator};

#[derive(Parser)]
struct Args {
    #[clap(long, short)]
    config: Option<Utf8PathBuf>,
    #[clap(long, short)]
    out_dir: Option<Utf8PathBuf>,
    #[clap(long)]
    lib_file: Option<Utf8PathBuf>,
    #[clap(long = "scaffolding")]
    scaffolding_mode: bool,
    #[clap(long = "crate")]
    crate_name: Option<String>,
    source: Utf8PathBuf,
}

struct UdlCrateRoot {
    path: Utf8PathBuf,
}

impl BindgenPathsLayer for UdlCrateRoot {
    fn get_crate_root(&self, _crate_name: &str) -> Option<Utf8PathBuf> {
        Some(self.path.clone())
    }
}

fn is_udl(source: &Utf8Path) -> bool {
    matches!(source.extension(), Some(ext) if ext.to_lowercase() == "udl")
}

fn bindgen_loader(args: &Args) -> Result<BindgenLoader> {
    // The first layer added takes precedence, so `[crate-roots]` comes first.
    let mut paths = BindgenPaths::default();
    let global_config = match &args.config {
        Some(path) => {
            let (global_config, crate_roots) = GlobalConfig::from_file(path)?;
            if let Some(crate_roots) = crate_roots {
                paths.add_layer(crate_roots);
            }
            global_config
        }
        None => GlobalConfig::default(),
    };

    if is_udl(&args.source) {
        let crate_root =
            uniffi_bindgen::guess_crate_root(&args.source).context("Failed to guess crate root")?;
        paths.add_layer(UdlCrateRoot {
            path: crate_root.to_owned(),
        });
    } else {
        paths.add_cargo_metadata_layer(false)?;
    }

    Ok(BindgenLoader::new(paths, global_config))
}

fn out_dir(args: &Args) -> Result<Utf8PathBuf> {
    if let Some(out_dir) = &args.out_dir {
        return Ok(out_dir.clone());
    }
    if !is_udl(&args.source) {
        bail!("--out-dir is required when generating from a library");
    }
    let parent = args
        .source
        .parent()
        .context("File has no parent directory")?;
    Ok(parent.to_owned())
}

fn refresh_component_interfaces(components: &mut [Component<gen_cpp::Config>]) {
    // Clear already existing `ComponentInterface` copies
    for component in components.iter_mut() {
        component.ci.set_all_component_interfaces(Vec::new());
    }
    // Set new copies after renames were applied
    let all_cis: Vec<_> = components.iter().map(|c| c.ci.clone()).collect();
    for component in components.iter_mut() {
        component.ci.set_all_component_interfaces(all_cis.clone());
    }
}

fn generate(args: Args) -> Result<()> {
    if args.lib_file.is_some() && !is_udl(&args.source) {
        bail!("--lib-file can only be used when generating from a UDL file");
    }

    let generator = CppBindingGenerator {
        scaffolding_mode: args.scaffolding_mode,
    };
    let settings = GenerationSettings {
        out_dir: out_dir(&args)?,
        ..Default::default()
    };
    let loader = bindgen_loader(&args)?;

    let metadata = loader.load_metadata(&args.source)?;
    if let Some(crate_name) = &args.crate_name {
        if !metadata.contains_key(crate_name) {
            bail!("No UniFFI metadata found for crate {crate_name}");
        }
    }

    // A UDL file holds a single interface
    let mut cis = loader.load_cis(metadata)?;
    if let (Some(lib_file), [ci]) = (&args.lib_file, cis.as_mut_slice()) {
        macro_metadata::add_to_ci_from_library(ci, lib_file)?;
    }

    let mut components =
        loader.load_components(cis, |_, root_toml| generator.new_config(&root_toml))?;
    generator.update_component_configs(&settings, &mut components)?;

    // The FFI functions have to be derived after the renames
    for component in components.iter_mut() {
        component
            .ci
            .derive_ffi_funcs()
            .context("Failed to derive FFI functions")?;
    }

    // `load_cis` returns a Vec of `ComponentInterface` where each of them contains a copy of the rest. These copies
    // are done before the renames apply, so it must be refreshed to take renames into account.
    refresh_component_interfaces(&mut components);

    if let Some(crate_name) = &args.crate_name {
        components.retain(|c| c.ci.crate_name() == crate_name);
    }

    fs::create_dir_all(&settings.out_dir)?;
    generator.write_bindings(&settings, &components)
}

fn main() {
    let args = Args::parse();
    let context = if is_udl(&args.source) {
        "Failed to generate external bindings"
    } else {
        "Failed to generate bindings using library mode"
    };

    generate(args).context(context).unwrap();
}
