unit Main;
interface
uses Vcl.ExtCtrls;
type
 TDecoy = class procedure Clear; procedure Refresh(N: Integer); end;
 TOwner = class
  FPanel: TPanel;
  procedure Run;
 end;
implementation
procedure TDecoy.Clear; begin end;
procedure TDecoy.Refresh(N: Integer); begin end;
procedure TOwner.Run;
begin
  FPanel.Controls.Clear;
  FPanel.Parent.Refresh(1);
end;
end.