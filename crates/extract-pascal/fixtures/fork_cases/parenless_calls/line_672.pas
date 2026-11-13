unit Main;

interface

uses Helpers;

type
  TMyHighlighter = class(TSynCustomHighlighter)
  public
    procedure Next;
    procedure Reset;
    function Count: Integer;
  end;

implementation

procedure TMyHighlighter.Next;
var
  C: Char;
begin
  Inc(Run);
  C := FLine[Run];
  if Limit > 0 then
    Exit;
end;

procedure TMyHighlighter.Reset;
begin
  Limit := 0;
end;

function TMyHighlighter.Count: Integer;
begin
  Count := Run;
end;

end.
