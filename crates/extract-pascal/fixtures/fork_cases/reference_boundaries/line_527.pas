unit Wire;
interface
type
 TLogger2 = class procedure Emit(const S: string); procedure Write(const S: string); end;
 TBuilder = class constructor Make(N: Integer); procedure Build; end;
 TDecoy = class procedure Emit(const S: string); procedure Write(const S: string); procedure Build; end;
 TWirer = class procedure CallEmit; end;
implementation
procedure TLogger2.Emit(const S: string); begin end;
procedure TLogger2.Write(const S: string); begin end;
constructor TBuilder.Make(N: Integer); begin end;
procedure TBuilder.Build; begin end;
procedure TDecoy.Emit(const S: string); begin end;
procedure TDecoy.Write(const S: string); begin end;
procedure TDecoy.Build; begin end;
procedure TWirer.CallEmit;
begin
  TLogger2.Create.Emit('x');
  TLogger2.Create.Write('y');
  TBuilder.Make(1).Build;
end;
end.