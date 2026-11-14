
let
  inherit lib;
  inherit (pkgs) stdenv writeShellScriptBin;
in
stdenv.mkDerivation {}
