unit Chain;
interface
type
  TSeries = class
    Visible: Boolean;
    procedure BeginUpdate;
  end;
  TPanel = class
    function ActiveModelSeries: TSeries;
  end;
  TConsumer = class
    FProjectPanel: TPanel;
    procedure UseStatement;
    procedure UseExplicit;
    function UseCondition: Boolean;
    function UseAssignment: TSeries;
  end;
  TDecoy = class
    function Visible: Boolean;
    procedure BeginUpdate;
  end;
implementation
procedure TSeries.BeginUpdate; begin end;
function TPanel.ActiveModelSeries: TSeries; begin Result := nil; end;
procedure TConsumer.UseStatement;
begin FProjectPanel.ActiveModelSeries.BeginUpdate; end;
procedure TConsumer.UseExplicit;
begin FProjectPanel.ActiveModelSeries().BeginUpdate(); end;
function TConsumer.UseCondition: Boolean;
begin
  if FProjectPanel.ActiveModelSeries.Visible then Result := True;
end;
function TConsumer.UseAssignment: TSeries;
begin Result := FProjectPanel.ActiveModelSeries; end;
function TDecoy.Visible: Boolean; begin Result := False; end;
procedure TDecoy.BeginUpdate; begin end;
end.