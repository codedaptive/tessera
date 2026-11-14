unit Emf;
interface
type
  TCanvas2 = class procedure Stroke; end;
  TEnum = class Canvas: TCanvas2; end;
  TDecoy = class procedure Stroke; end;
  TRec = record X: Integer; end;
  PRec = ^TRec;
  THost = class
    FEnum: TEnum;
    procedure Run(R: PRec; E: TEnum);
  end;
implementation
procedure TCanvas2.Stroke; begin end;
procedure TDecoy.Stroke; begin end;
procedure THost.Run(R: PRec; E: TEnum);
begin
  with R^ do
  begin
    E.Canvas.Stroke;
    FEnum.Canvas.Stroke;
  end;
end;
end.