unit Unit1;

interface

type
  TChild = class;

  TBase = class
  public
    function Ready: Boolean;
  end;

  TChild = class(TBase)
  public
    procedure Run;
  end;

implementation

function TBase.Ready: Boolean;
begin
  Result := True;
end;

procedure TChild.Run;
begin
  if Ready then
    Exit;
end;

end.
