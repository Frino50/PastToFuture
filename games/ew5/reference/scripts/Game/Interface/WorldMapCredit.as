package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   
   public class WorldMapCredit extends MovieClip
   {
      
      public var btn_back:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      public function WorldMapCredit()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_back.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         trace("init credit ... ok !");
      }
      
      public function destroy() : *
      {
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy credit ... ok !");
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.destroy();
      }
   }
}

