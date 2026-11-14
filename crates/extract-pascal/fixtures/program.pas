program MyApp;
uses SysUtils;
const MaxCount = 3;
var Counter: Integer;
procedure Run;
  procedure Nested;
  begin
    WriteLn('hello');
  end;
begin
  Nested;
end;
begin
  Run;
end.
