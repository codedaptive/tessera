unit Wire;
interface
type
 TGet = function: Integer of object;
 TGetAlias = TGet;
 TProvider = class function Value: Integer; end;
 TWirer = class
  FProvider: TProvider;
  procedure Locals;
 end;
implementation
function TProvider.Value: Integer; begin Result := 1; end;
procedure TWirer.Locals;
var
  Named: TGet;
  Aliased: TGetAlias;
  Written: function: Integer of object;
  Closure: reference to function: Integer;
  Number: Integer;
begin
  Named := FProvider.Value;
  Aliased := FProvider.Value;
  Written := FProvider.Value;
  Closure := FProvider.Value;
  Number := FProvider.Value;
end;
end.