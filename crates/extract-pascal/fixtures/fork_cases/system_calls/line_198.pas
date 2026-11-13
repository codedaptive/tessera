unit Lib;

interface

type
{$IFNDEF UNICODE}
  UnicodeString = WideString;
{$ENDIF}
  RawUtf8 = type AnsiString;

{$IFNDEF COMPILER_3_UP}
procedure Assert(Expr: Boolean); { stub for Delphi 2 }
{$ENDIF}
function UpperCase(const S: RawUtf8): RawUtf8;

implementation

{$IFNDEF COMPILER_3_UP}
procedure Assert(Expr: Boolean); begin end;
{$ENDIF}
function UpperCase(const S: RawUtf8): RawUtf8; begin Result := S; end;

end.
