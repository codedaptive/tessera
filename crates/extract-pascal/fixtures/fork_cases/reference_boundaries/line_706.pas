unit Scope;
interface
type
 TField = class procedure Run; end;
 TLocal = class procedure Run; end;
 TScoped = class Receiver: TField; procedure UseLocalNested; end;
implementation
procedure TField.Run; begin end;
procedure TLocal.Run; begin end;
procedure TScoped.UseLocalNested;
 procedure Inner;
 var Receiver: TLocal;
 begin Receiver.Run; end;
begin Receiver.Run; end;
end.