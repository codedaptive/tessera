unit Main;
interface
type
 TModel = class;
 TPanel = class Model: TModel; end;
 TModel = class procedure Recalc; end;
implementation
procedure TModel.Recalc; begin end;
procedure Run(Panel: TPanel); begin Panel.Model.Recalc; end;
end.