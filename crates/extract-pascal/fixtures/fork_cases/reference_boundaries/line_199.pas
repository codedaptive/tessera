unit Main;
interface
type
 TPanel = class procedure Refresh; end;
 TConsumer = class
  function ActivePanel: TPanel;
  procedure Run;
 end;
implementation
procedure TPanel.Refresh; begin end;
function TConsumer.ActivePanel: TPanel; begin Result := nil; end;
procedure TConsumer.Run; begin ActivePanel.Refresh; end;
end.