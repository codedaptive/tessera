unit Main;
interface
type
 TField = class procedure Run; end;
 TLocal = class procedure Run; end;
 TConsumer = class
  Receiver: TField;
  procedure UseLocal;
 end;
implementation
procedure TField.Run; begin end;
procedure TLocal.Run; begin end;
procedure TConsumer.UseLocal;
begin
 var Receiver: TLocal;
 Receiver.Run;
end;
end.