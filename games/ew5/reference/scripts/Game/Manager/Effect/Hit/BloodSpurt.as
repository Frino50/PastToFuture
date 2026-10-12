package Game.Manager.Effect.Hit
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class BloodSpurt extends MovieClip
   {
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var clip:* = null;
      
      private var _dx:int = 0;
      
      private var _dy:int = 0;
      
      private var _is_paused:Boolean = false;
      
      public function BloodSpurt()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.clip = null;
         this.mGF = null;
      }
      
      public function init(param1:*, param2:int = 0, param3:int = 0, param4:int = 1, param5:* = null) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.clip = param5;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this.gotoAndPlay(1);
         this._dx = this._dy = 0;
         if(this.clip)
         {
            this._dx = param2 - this.x;
            this._dy = param3 - this.y;
         }
         this.scaleX = 0.8 + Math.random() * 0.4;
         this.scaleY = 0.8 + Math.random() * 0.4;
         if(param4 > 0)
         {
            this.scaleX *= -1;
         }
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      public function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
               this.stop();
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
            this.play();
         }
         return this._is_paused;
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            if(this.clip)
            {
               this.x += this._dx;
               this.y += this._dy;
            }
         }
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
         }
      }
   }
}

