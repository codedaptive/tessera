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
  Before: TObject;

  procedure Inner;
  begin
    Read;
    Before.Free;
    Helper(Count(Before));
  end;

var
  Log: Integer;

  procedure Second(Helper: Integer);
  begin
    Log := Helper + 1;
  end;

begin
  Inner;
  Second(1);
end;

end.
