unit Main;
interface
type
 TGet = function: Integer of object;
 TProvider = class function Value: Integer; end;
 TDecoy = class function Value: Integer; end;
 TConsumer = class
  procedure Other(FProvider: TDecoy; Callback: TGet);
  FProvider: TProvider;
  Callback: Integer;
  procedure Evaluate;
 end;
implementation
function TProvider.Value: Integer; begin Result := 1; end;
function TDecoy.Value: Integer; begin Result := 2; end;
procedure TConsumer.Other(FProvider: TDecoy; Callback: TGet); begin end;
procedure TConsumer.Evaluate; begin Callback := FProvider.Value; end;
end.