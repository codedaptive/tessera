unit App;
interface
uses My.Core.Utils;
implementation
procedure Run;
var X: Integer;
begin
  X := My.Core.Utils.Helper(1);
  My.Core.Utils.Reset;
end;
end.