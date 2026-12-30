{
  description = "A cli tool that list the active windows in niri/hyprland";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };
        rustPlatform = pkgs.rustPlatform;
      in
      {
        packages.default = rustPlatform.buildRustPackage {
          pname = "listwindows";
          version = "0.2.1";
          src = self;

          cargoLock.lockFile = ./Cargo.lock;
          vendorSha256 = pkgs.lib.fakeSha256;
          cargoBuildFlags = [ "--release" ];

          nativeBuildInputs = [
            pkgs.rust-analyzer
            pkgs.rustc
            pkgs.cargo
          ];

          buildPhase = ''
            cargo build --release
          '';

          installPhase = ''
            mkdir -p $out/bin
            cp target/release/$pname $out/bin
          '';

          shellHook = "";
        };
        devShells.default = pkgs.mkShell {
          NIX_DEV_SHELL = "listwindows";
          nativeBuildInputs = [
            pkgs.rust-analyzer
            pkgs.rustfmt
            pkgs.clippy
            pkgs.rustc
            pkgs.cargo
          ];

        };
      }
    );
}
