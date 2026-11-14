unit Main;
interface
uses System.Classes;
type
 TController = class procedure HandleClick(Sender: TObject); end;
 TConsumer = class
  FController: TController;
  Callback: TNotifyEvent;
  procedure Wire;
 end;
implementation
procedure TController.HandleClick(Sender: TObject); begin end;
procedure TConsumer.Wire; begin Callback := FController.HandleClick; end;
end.