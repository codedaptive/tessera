unit Unit1;

interface

type
  TSeries = class
  public
    procedure BeginUpdate;
    function Visible: Boolean;
  end;

  TPanel = class
  public
    function ActiveSeries: TSeries;
  end;

  TForm1 = class
  private
    FPanel: TPanel;
    function CurrentPanel: TPanel;
  public
    procedure Run;
    procedure RunWith(APanel: TPanel);
  end;

implementation

procedure TSeries.BeginUpdate; begin end;
function TSeries.Visible: Boolean; begin Result := True; end;
function TPanel.ActiveSeries: TSeries; begin Result := nil; end;
function TForm1.CurrentPanel: TPanel; begin Result := FPanel; end;

procedure TForm1.Run;
begin
  FPanel.ActiveSeries.BeginUpdate;
  if CurrentPanel.ActiveSeries.Visible then
    Exit;
end;

procedure TForm1.RunWith(APanel: TPanel);
var
  S: TSeries;
begin
  S := APanel.ActiveSeries;
  if S.Visible then
    Exit;
end;

end.
