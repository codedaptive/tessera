unit Unit1;

interface

type
  TFoo = class
  public
    procedure DoIt;
    function Ready: Boolean;
  end;

  TDecoy = class
  public
    procedure DoIt;
  end;

  NullableInt = record
    procedure SetNull;
  end;

  TPair = record
    Lo, Hi: Integer;
  end;
  PPair = ^TPair;

function GetObj(N: Integer): TObject;
procedure Run(Sender: TObject; var V; P: Pointer);

implementation

procedure TFoo.DoIt; begin end;
function TFoo.Ready: Boolean; begin Result := True; end;
procedure TDecoy.DoIt; begin end;
procedure NullableInt.SetNull; begin end;
function GetObj(N: Integer): TObject; begin Result := nil; end;

procedure Run(Sender: TObject; var V; P: Pointer);
var
  F: TFoo;
begin
  TFoo(Sender).DoIt;
  TFoo(GetObj(1)).DoIt();
  if TFoo(Sender).Ready then Exit;
  F := TFoo(Sender);
  NullableInt(V).SetNull;
  PPair(P)^.Lo := 1;
end;

end.
