unit Brk;

interface

type
  TField = class
    function Value: Integer;
  end;
  TLocal = class
    function Value: Integer;
  end;
  TScoped = class
    Receiver: TField;
    function UseLocal: Integer;
  end;

implementation

function TField.Value: Integer;
begin
  Result := 1;
end;

function TLocal.Value: Integer;
begin
  Result := 2;
end;

function TScoped.UseLocal: Integer;

  procedure Inner;
  var
    Receiver: TLocal;
  begin
    Receiver := nil;
  end;

var
  N: Integer;
begin
  N := Receiver.Value;
  Result := N;
end;

begin
end.
