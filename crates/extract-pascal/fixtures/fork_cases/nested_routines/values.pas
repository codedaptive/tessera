unit Values;

interface

const
  MAX_DEPTH = 10;
  OP_EXACTLY = 3;
  OP_ANY = 4;

function Parse(N: Integer): Integer;

implementation

function Parse(N: Integer): Integer;

  function Unquote(C: Integer): Integer;
  begin
    Result := C + OP_ANY;
  end;

begin
  if N > MAX_DEPTH then
    Result := OP_EXACTLY
  else
    Result := Unquote(N);
end;

end.
