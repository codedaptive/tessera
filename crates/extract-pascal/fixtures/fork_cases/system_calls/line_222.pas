unit Main;

interface

uses SysUtils, Lib;

procedure Run(P: Pointer; const S: RawUtf8);

implementation

procedure Run(P: Pointer; const S: RawUtf8);
begin
  Assert(P <> nil);
  if UnicodeString(P) <> '' then
    UpperCase(S);
end;

end.
