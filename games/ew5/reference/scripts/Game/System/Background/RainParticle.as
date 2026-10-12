package Game.System.Background
{
   import flash.display.Sprite;
   import flash.events.Event;
   
   public class RainParticle extends Sprite
   {
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var bgMgr:*;
      
      private var lifeSpan:int = 120;
      
      private var rad:Number = 0;
      
      private var vx:Number = 0;
      
      private var vy:Number = 0;
      
      public function RainParticle()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.bgMgr = null;
         this.mGF = null;
      }
      
      public function initialise(param1:*, param2:*, param3:int = 0, param4:int = 0) : *
      {
         this.mGF = param1;
         this.bgMgr = param2;
         this.dispCont = this.mGF.contFILTER;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param3;
         this.y = param4;
         this.scaleX = this.scaleY = Math.round((Math.random() * 0.8 + 0.3) * 10) / 10;
         this.vx = -5;
         this.vy = 50;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         if(this.y > this.bgMgr.getFloorY(this.x - this.mGF.contSCROLL.x))
         {
            this.destroy();
            return;
         }
         this.x += this.vx;
         this.y += Math.random() * this.vy;
         this.lifeSpan = Math.max(this.lifeSpan - 1,0);
         if(this.lifeSpan <= 0)
         {
            this.destroy();
         }
      }
   }
}

