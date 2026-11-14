unit Globals;
interface
type
 TPanel = class procedure Refresh; end;
 TApplication = class Panel: TPanel; end;
var MainForm: TApplication;
implementation
procedure TPanel.Refresh; begin end;
end.