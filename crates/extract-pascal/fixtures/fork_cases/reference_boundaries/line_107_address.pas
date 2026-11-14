unit Main;
interface
type
 TGet = function: Integer of object;
 TSeries = class function GetCount: Integer; end;
 TPanel = class function Series: TSeries; end;
 TConsumer = class
  FPanel: TPanel;
  Callback: TGet;
  procedure Wire;
 end;
implementation
function TSeries.GetCount: Integer; begin Result := 1; end;
function TPanel.Series: TSeries; begin Result := nil; end;
procedure TConsumer.Wire; begin Callback := @FPanel.Series.GetCount; end;
end.