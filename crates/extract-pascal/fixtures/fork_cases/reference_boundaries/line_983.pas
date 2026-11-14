unit Scope;
interface
type
 TScoped = class procedure Fire; end;
implementation
procedure TScoped.Fire;
  procedure Late; forward;
  function Later(N: Integer;
    M: Integer): Integer; forward;
  procedure Early;
  begin
    Late;
    Later(1, 2);
  end;
  procedure Late; begin end;
  function Later(N: Integer; M: Integer): Integer; begin Result := N + M; end;
begin
  Early;
end;
end.