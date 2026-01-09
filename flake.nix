{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, utils }:
    utils.lib.eachDefaultSystem
      (system:
        let
          pkgs = import nixpkgs {
            inherit system;
            config = {
              allowUnfree = true;
            };
            overlays = [ ];
          };
        in
        {
          packages = {
            tuicr = pkgs.rustPlatform.buildRustPackage {
              pname = "tuicr";
              version = "0.1.0";
              src = ./.;

              cargoLock = {
                lockFile = ./Cargo.lock;
              };

              # Skip tests during build (they require a git repository)
              doCheck = false;

              nativeBuildInputs = with pkgs; [
                pkg-config
              ];

              buildInputs = with pkgs; [
                openssl
                libgit2
              ] ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
                # Linux-specific dependencies for arboard clipboard
                xorg.libxcb
                xorg.libX11
              ];

              meta = with pkgs.lib; {
                description = "Terminal UI for Code Reviews - review changes made by coding agents";
                homepage = "https://github.com/agavra/tuicr";
                license = licenses.mit;
                maintainers = [ ];
                mainProgram = "tuicr";
              };
            };

            default = self.packages.${system}.tuicr;
          };

          devShells.default =
            with pkgs;
            mkShell {
              buildInputs =
                [
                  # Rust toolchain
                  cargo
                  rustc
                  rustfmt
                  rust-analyzer
                  clippy

                  # Development tools
                  cargo-watch

                  # Native dependencies
                  pkg-config
                  openssl
                  libgit2
                ] ++ lib.optionals stdenv.hostPlatform.isDarwin [
                  # macOS-specific
                  iconv
                ] ++ lib.optionals stdenv.hostPlatform.isLinux [
                  # Linux-specific
                  xorg.libxcb
                  xorg.libX11
                ];
            };
        });
}
