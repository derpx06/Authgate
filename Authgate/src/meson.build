pkgdatadir = get_option('prefix') / get_option('datadir') / meson.project_name()
gnome = import('gnome')

gnome.compile_resources('authgate',
  'authgate.gresource.xml',
  gresource_bundle: true,
  install: true,
  install_dir: pkgdatadir,
)

cargo_bin = find_program('cargo')
cargo_target_dir = meson.project_build_root() / 'src'
cargo_env = environment()
cargo_env.set('CARGO_HOME', meson.project_build_root() / 'cargo-home')
cargo_env.set('AUTHGATE_LOCALEDIR', get_option('prefix') / get_option('localedir'))
cargo_env.set('AUTHGATE_PKGDATADIR', pkgdatadir)

if get_option('buildtype') == 'release'
  cargo_profile_args = [ '--release' ]
  rust_target = 'release'
else
  cargo_profile_args = []
  rust_target = 'debug'
endif

cargo_build_helper = meson.project_source_root() / 'scripts' / 'cargo-build.sh'
shell = find_program('sh')

cargo_build = custom_target(
  'cargo-build',
  build_by_default: true,
  build_always_stale: true,
  output: meson.project_name(),
  console: true,
  install: true,
  install_dir: get_option('bindir'),
  env: cargo_env,
  command: [
    shell,
    cargo_build_helper,
    cargo_bin,
    meson.project_source_root() / 'Cargo.toml',
    cargo_target_dir,
    rust_target,
    '@OUTPUT@',
  ] + cargo_profile_args,
)
