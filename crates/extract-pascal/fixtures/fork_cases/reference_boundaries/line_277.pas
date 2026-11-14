unit Main;
interface
type TPanel = class procedure Refresh; end;
implementation
procedure TPanel.Refresh; begin end;
procedure Run(Sender: TObject); begin (Sender as TPanel).Refresh; end;
end.