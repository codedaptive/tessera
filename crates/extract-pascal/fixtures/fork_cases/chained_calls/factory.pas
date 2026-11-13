unit Unit1;

interface

type
  TBar = class
    procedure DoIt;
  end;
  TDecoy = class
    procedure DoIt;
  end;
  TFoo = class
    class function GetInstance: TBar;
  end;

procedure Run;

implementation

procedure TBar.DoIt; begin end;
procedure TDecoy.DoIt; begin end;
class function TFoo.GetInstance: TBar; begin Result := nil; end;

procedure Run;
begin
  TFoo.GetInstance().DoIt();
end;

end.
