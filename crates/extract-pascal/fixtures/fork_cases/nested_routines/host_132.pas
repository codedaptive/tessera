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

  procedure First;
  begin
    Log('first');
  end;

  procedure Again(N: Integer);
  begin
    if N > 0 then
      Again(N - 1);
    First;
  end;

  procedure Level1;

    procedure Level2;
    begin
      Again(2);
      Level1;
    end;

  begin
    Level2;
  end;

begin
  Level1;
end;

end.
