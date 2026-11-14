unit Lib;

interface

type
  TNotifyEvent = procedure(Sender: TObject) of object;

  TStranger = class
  private
    FOnChange: TNotifyEvent;
  end;

implementation

end.
