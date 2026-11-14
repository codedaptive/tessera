unit Wire;
interface
type
 TProvider = class function Value: Integer; function IsTop: Boolean; end;
 TWirer = class
  FProvider: TProvider;
  FOnCount: Integer;
  FOnTop: Boolean;
  procedure Wire;
 end;
implementation
function TProvider.Value: Integer; begin Result := 1; end;
function TProvider.IsTop: Boolean; begin Result := True; end;
procedure TWirer.Wire;
begin
  FOnCount := FProvider.Value;
  FOnTop := FProvider.IsTop;
end;
end.