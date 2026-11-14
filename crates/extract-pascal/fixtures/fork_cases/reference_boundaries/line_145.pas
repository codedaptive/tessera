unit Main;
interface
type
 TGet = function: Integer of object;
 TFactory = class function MakeHandler: TGet; end;
 TConsumer = class
  FFactory: TFactory;
  Callback: TGet;
  procedure Wire;
 end;
implementation
function TFactory.MakeHandler: TGet; begin Result := nil; end;
procedure TConsumer.Wire; begin Callback := FFactory.MakeHandler; end;
end.