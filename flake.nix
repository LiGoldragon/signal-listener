{
  description = "Generated Listener contracts on the shared build base";
  inputs.base.url = "github:LiGoldragon/build-base";
  outputs = { self, base }:
    let
      contractCheck = check: check "signal-listener" [ "datom" ];
    in
    base.lib.workspaceOutputs {
      cargoNix = ./Cargo.nix;
      memberChecks = { check, ... }: { signal-listener = contractCheck check; };
      extraChecks = { check, pkgs, toolchain, ... }: {
        # The member build checks the generated projection in build.rs.
        signal-listener-generated = contractCheck check;
        fmt = pkgs.runCommand "signal-listener-format" { nativeBuildInputs = [ toolchain ]; } ''
          rustfmt --edition 2024 --check ${./src}/lib.rs ${./build.rs}
          touch $out
        '';
      };
    };
}
