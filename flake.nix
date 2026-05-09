{
  description = "crc Code Reverse-engineering Cracker";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
    crane = {
      url = "github:ipetkov/crane";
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
          fn (rec {
            inherit system;
            pkgs = import nixpkgs { inherit system; };
            craneLib = crane.mkLib pkgs;
            src = ./.;
            cargoArtifacts = craneLib.buildDepsOnly { inherit src; };
          })
        );
    in
    {
      checks = forAllSystems (
        {
          pkgs,
          craneLib,
          cargoArtifacts,
          src,
          ...
        }:
        {
          crc = craneLib.buildPackage {
            inherit src cargoArtifacts;
            doCheck = false;
          };

          crc-clippy = craneLib.cargoClippy {
            inherit src cargoArtifacts;
            cargoClippyExtraArgs = "--all-targets -- --deny warnings";
          };

          crc-doc = craneLib.cargoDoc {
            inherit src cargoArtifacts;
            env.RUSTDOCFLAGS = "--deny warnings";
          };

          crc-fmt = craneLib.cargoFmt { inherit src; };

          crc-nextest = craneLib.cargoNextest {
            inherit src cargoArtifacts;
            partitions = 1;
            partitionType = "count";
            cargoNextestPartitionsExtraArgs = "--no-tests=pass";
          };
        }
      );

      apps = forAllSystems (
        {
          craneLib,
          cargoArtifacts,
          src,
          ...
        }:
        {
          default = {
            type = "app";
            program =
              let
                package = craneLib.buildPackage {
                  inherit src cargoArtifacts;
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
