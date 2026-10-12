package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   
   public class PopInfoMenu extends MovieClip
   {
      
      public var btn_close:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      public function PopInfoMenu()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_close.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.gotoAndStop(1);
         trace("init info ... ok !");
      }
      
      public function destroy() : *
      {
         this.btn_close.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy info ... ok !");
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.destroy();
      }
   }
}

