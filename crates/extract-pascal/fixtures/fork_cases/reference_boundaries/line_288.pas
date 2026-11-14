unit Main;
interface
type TPanel = class procedure Refresh; end;
implementation
procedure TPanel.Refresh; begin end;
procedure Run; var Panels: array of TPanel; begin Panels[0].Refresh; end;
end.