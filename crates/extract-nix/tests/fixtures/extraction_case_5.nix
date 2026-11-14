
{ pkgs, newScope }:
let
  hello = pkgs.callPackage ./pkgs/hello { };
  tools = pkgs.callPackages ../tools/all.nix { };
  dynamic = pkgs.callPackage pkgPath { };
in
{
  inherit hello tools dynamic;
}
