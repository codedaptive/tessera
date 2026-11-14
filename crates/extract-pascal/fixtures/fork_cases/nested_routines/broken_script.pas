procedure First
begin
end;

function Second : Integer
var
   i : Integer;
begin
   i := 1;
   Result := Helper(i);
end;

type
   TThing = class
      method Run : String;
      method Stop;
   end;

method TThing.Run : String
begin
   Result := '';
end;

method TThing.Stop
const
   c = 2;
begin
end;
