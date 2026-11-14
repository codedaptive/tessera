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

  procedure Outer;

    procedure Hidden(N: Integer);
    begin
    end;

  begin
    Hidden(1);
  end;

  procedure Peer;
  begin
    Hidden(2);
    Helper(3);
  end;

begin
  Outer;
  Peer;
end;

procedure Tidy;

  procedure Helper(N: Integer);
  begin
  end;

begin
  Helper(4);
end;

end.
