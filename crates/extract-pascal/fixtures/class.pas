unit Test;
interface
type
  TObj = class
  private
    FName: string;
  protected
    procedure Hidden;
  public
    class function Create: TObj; static;
    property Name: string read FName write FName;
  published
    procedure Show;
  end;
implementation
end.
