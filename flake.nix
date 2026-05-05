{
  description = "crc Code Reverse-engineering Cracker";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
    crane = {
      url = "github:ipetkov/crane";
      inputs = {
        nixpkgs.follows = "nixpkgs";
      };
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
    }:
    let
      inherit (nixpkgs) lib;
      systems = lib.systems.flakeExposed;
      forAllSystems =
        with nixpkgs.lib;
        fn:
        genAttrs systems (
          system:
          fn (
            let
              pkgs = import nixpkgs { inherit system; };
            in
            {
              inherit system pkgs;

              craneLib = crane.mkLib pkgs;
              cargoArtifacts = craneLib.buildDepsOnly commonArgs;
              src = ./.;
            }
          )
        );
    in
    {
      apps = forAllSystems (
        {
          craneLib,
          cargoArtifacts,
          ...
        }:
        {
          default = {
            type = "app";
            program =
              let
                package = craneLib.buildPackage {
                  inherit cargoArtifacts;
                };
              in
              "${package}/bin/crane";
          };
        }
      );
      devShells = forAllSystems (
        {
          pkgs,
          craneLib,
          system,
          ...
        }:
        {
          default = craneLib.devShell { };
        }
      );
    };
}
