unit Main;
interface
type
 TGet = function: Integer of object;
 TProvider = class function Value: Integer; end;
 TConsumer = class
  FProvider: TProvider;
  Callback: TGet;
  Ready: Boolean;
  procedure Wire;
 end;
implementation
function TProvider.Value: Integer; begin Result := 1; end;
procedure TConsumer.Wire; begin if Ready then Callback := FProvider.Value else Callback := nil; end;
end.