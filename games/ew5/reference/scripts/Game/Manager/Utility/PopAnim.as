package Game.Manager.Utility
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class PopAnim extends MovieClip
   {
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      public function PopAnim()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.gotoAndPlay(1);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
         }
      }
   }
}

