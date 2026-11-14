unit Os;

interface

uses Hash;

procedure Entropy;
procedure Init;

implementation

{$I Os.windows.inc}

procedure Init;
begin
  OsLog('init');
end;

end.
