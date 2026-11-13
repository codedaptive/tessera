unit Main;
interface
uses Builders;
implementation
procedure Run; begin Builders.TBuilder.Create().Build; end;
end.