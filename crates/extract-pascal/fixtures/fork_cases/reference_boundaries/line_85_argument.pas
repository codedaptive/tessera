unit Main;
interface
type
 TBuilder = class(TObject)
  constructor Create(I: Integer);
  procedure Build;
 end;
 TDecoy = class procedure Build; end;
implementation
 constructor TBuilder.Create(I: Integer); begin end;
procedure TBuilder.Build; begin end;
procedure TDecoy.Build; begin end;
procedure Run; begin TBuilder.Create(1).Build; end;
end.