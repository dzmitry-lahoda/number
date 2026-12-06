{
  description = "Composable exact number checks";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-darwin"
        "x86_64-linux"
      ];

      forAllSystems =
        function:
        nixpkgs.lib.genAttrs systems (
          system:
          function {
            pkgs = import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            };
          }
        );

      checkPackages = pkgs: [
        pkgs.cargo-hack
        (pkgs.rust-bin.stable."1.100.1".minimal.override {
          extensions = [
            "clippy"
            "rustfmt"
          ];
        })
      ];
    in
    {
      apps = forAllSystems (
        { pkgs }:
        let
          check = pkgs.writeShellApplication {
            name = "number-check";
            runtimeInputs = checkPackages pkgs;
            text = ''
              cargo number-fmt
              cargo number-clippy
              cargo number-test
              cargo number-example
              cargo number-powerset
            '';
          };
        in
        {
          check = {
            type = "app";
            program = "${check}/bin/number-check";
          };
          default = {
            type = "app";
            program = "${check}/bin/number-check";
          };
        }
      );

      devShells = forAllSystems (
        { pkgs }:
        {
          default = pkgs.mkShell {
            packages = checkPackages pkgs;
          };
        }
      );

      formatter = forAllSystems ({ pkgs }: pkgs.nixfmt);
    };
}
