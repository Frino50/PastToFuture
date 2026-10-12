package Game.Interface
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.*;
   
   public class IntroSponsor extends MovieClip
   {
      
      private var mGF:*;
      
      private var dispCont:*;
      
      public function IntroSponsor()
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
         this.addEventListener(MouseEvent.CLICK,this.mouseClick,false,0,true);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         trace("init sponsor ... ok !");
      }
      
      public function destroy() : *
      {
         this.removeEventListener(MouseEvent.CLICK,this.mouseClick);
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         trace("destroy sponsor ... ok !");
      }
      
      private function mouseClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:* = undefined;
         if(this.currentFrame >= this.totalFrames)
         {
            _loc2_ = new cover_mc();
            _loc2_.init(this.mGF);
            this.destroy();
         }
      }
   }
}

