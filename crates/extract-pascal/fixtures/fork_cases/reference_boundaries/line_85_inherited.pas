unit Main;
interface
type
 TBuilder = class(TObject)
  
  procedure Build;
 end;
 TDecoy = class procedure Build; end;
implementation
 
procedure TBuilder.Build; begin end;
procedure TDecoy.Build; begin end;
procedure Run; begin TBuilder.Create().Build; end;
end.