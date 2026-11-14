unit Main;
interface
type
 TField = class procedure Run; end;
 TLocal = class procedure Run; end;
 TConsumer = class Receiver: TField; procedure UseLocal; end;
implementation
procedure TField.Run; begin end;
procedure TLocal.Run; begin end;
procedure TConsumer.UseLocal;
 procedure Inner;
 var Receiver: TLocal;
 begin end;
 var Receiver: TLocal;
begin Receiver.Run; end;
end.