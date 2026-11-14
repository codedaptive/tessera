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
var
  Count: Integer;

  procedure Inner(N: Integer);
  var
    K: Integer;
  begin
    K := N + Count;
    Helper(K);
  end;

begin
  Inner(1);
end;

end.
