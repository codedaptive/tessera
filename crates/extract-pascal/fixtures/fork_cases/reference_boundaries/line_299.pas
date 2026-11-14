unit Main;
interface
uses System.Classes;
type TDecoy = class procedure Clear; end;
implementation
procedure TDecoy.Clear; begin end;
procedure Run(List: TStringList); begin List.Clear; end;
end.