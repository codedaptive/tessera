unit Wire;
interface
type
 TGet = function: Integer of object;
 TProvider = class function Value: Integer; end;
 TWirer = class
  FProvider: TProvider;
  Callback: TGet;
  FOnGet: TGet;
  function Own: Integer;
  procedure AtOnNamed;
  procedure AtCallback;
  procedure AtBareOwn;
 end;
implementation
function TProvider.Value: Integer; begin Result := 1; end;
function TWirer.Own: Integer; begin Result := 2; end;
procedure TWirer.AtOnNamed; begin FOnGet := @FProvider.Value; end;
procedure TWirer.AtCallback; begin Callback := @FProvider.Value; end;
procedure TWirer.AtBareOwn; begin Callback := @Own; end;
end.