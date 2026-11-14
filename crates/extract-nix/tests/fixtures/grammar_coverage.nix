# Line comment
/* Block comment */
{ pkgs ? import <nixpkgs> { }, lib, stdenv, ... }@args:

with lib;

assert args ? pkgs;

let
  version = "1.2.${toString 3}";
  src = ./src/${version};
  homepage = https://example.org/path;
  doc = ''
    indented ${version} text
    ''${escaped}
  '';
  rec_set = rec { a = 1; b = a + 1; };
  nested.attr."quoted key" = true;
  dyn.${version} = false;
  hasIt = rec_set ? a && !(rec_set ? c) || false;
  pick = if hasIt then rec_set.b else rec_set.a or 0;
  neg = -1 * 2 / 3 - 4;
  merged = { x = 1; } // { y = 2; };
  concat = [ 1 2 ] ++ [ 3 ];
  cmp = 1 < 2 && 2 >= 1 && 1 != 2 && 3 == 3 && 1 -> true;
  inherit (pkgs) hello;
  inherit lib;
  fn = { a, b ? 2, ... }: a + b;
  curried = x: y: z: x y z;
  callPackage = pkgs.callPackage ./pkgs/foo { inherit stdenv; };
  float = 3.14;
  hpath = ~/config.nix;
in
stdenv.mkDerivation {
  pname = "demo";
  inherit version src;
  buildInputs = with pkgs; [ hello (callPackage ../bar { }) ];
  meta = { description = "x"; license = licenses.mit; };
  passthru.tests = builtins.map (t: t + 1) [ 1 2 ];
}
