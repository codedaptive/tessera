
let
  local = import ./x.nix;
  defaultFile = builtins.import ./dir;
  packageSet = import <nixpkgs> {};
  fromSources = import sources.nixpkgs {};
  dynamic = import selectedPath;
in
local
