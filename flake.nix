{
    description = "A cli tool that list the active windows in niri/hyprland";

    inputs = {
        nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    };

    outputs = { self, nixpkgs }: 
    let
        pkgs = import nixpkgs {
            system = "x86_64-linux";
        };
    in
    {

        packages.${pkgs.system}.default = pkgs.stdenv.mkDerivation {
            pname = "listwindows";
            version = "0.1.0";
            src = ./.;

            nativeBuildInputs = [
                pkgs.rust-analyzer
                pkgs.cargo
                pkgs.rustc
            ];

            buildPhase = ''
                cargo build --release
            '';

            installPhase = ''
                mkdir -p $out/bin
                cp target/release/$pname $out/bin
            '';

            shellHook = ''
               export NIX_DEV_SHELL="$pname" 
            '';

        };

    };
}
