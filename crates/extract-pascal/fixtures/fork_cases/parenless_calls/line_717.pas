unit Unit1;

interface

type
  TMin = class
  public
    function Value: Integer;
    function Items: Integer;
    procedure Run(Value: Integer);
  end;

implementation

function TMin.Value: Integer; begin Result := 1; end;
function TMin.Items: Integer; begin Result := 1; end;

procedure TMin.Run(Value: Integer);
var
  X: Integer;
begin
  X := Value;
  for var Items in [1, 2] do
    X := X + Items;
end;

end.
