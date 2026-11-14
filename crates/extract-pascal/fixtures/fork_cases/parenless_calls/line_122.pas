unit Unit1;

interface

type
  TMin = class
  public
    procedure Before;
    procedure After;
    function Value: Integer;
    procedure UseValue;
  end;

procedure FreeProc;

implementation

procedure FreeProc;
begin
end;

procedure TMin.Before;
begin
end;

procedure TMin.After;
begin
  Before;
  freeproc;
end;

function TMin.Value: Integer;
begin
  Result := 1;
end;

procedure TMin.UseValue;
var
  X: Integer;
begin
  X := Value;
  if Value > 0 then
    Before;
end;

end.
