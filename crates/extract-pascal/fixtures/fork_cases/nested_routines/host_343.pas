unit Host;

interface

uses Lib;

type
  THost = class
  public
    procedure Read;
    procedure Fire;
    function Count(O: TObject): Integer;
  end;

  TOther = class
  public
    function Count(O: TObject): Integer;
  end;

implementation

function THost.Count(O: TObject): Integer; begin Result := 0; end;
procedure THost.Read; begin end;
function TOther.Count(O: TObject): Integer; begin Result := 1; end;

procedure THost.Fire;

  function Calc: Integer;
  begin
    Calc := 5;
  end;

  procedure Delete(Index: Integer);
  begin
  end;

begin
  if Calc > 0 then
    Delete(1);
end;

end.
