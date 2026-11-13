
{ lib, stdenv }:
let
  localValue = 10;
in
{
  exported = localValue;
  package = { name }: stdenv.mkDerivation { inherit name; };
  nested = {
    privateNested = true;
  };
  inherit (lib) licenses;
}
