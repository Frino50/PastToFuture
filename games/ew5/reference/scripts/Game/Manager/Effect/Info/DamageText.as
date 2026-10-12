package Game.Manager.Effect.Info
{
   import flash.display.Sprite;
   import flash.events.Event;
   import flash.text.TextField;
   
   public class DamageText extends Sprite
   {
      
      public var val:TextField;
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var lifeSpan:int = 20;
      
      private var alpha_fade:Number = 0.2;
      
      private var vx:Number = 1;
      
      private var vy:Number = 5;
      
      public function DamageText()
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
      
      public function initialise(param1:*, param2:int = 0, param3:int = 0, param4:Number = 0, param5:Number = 0, param6:String = "") : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contINFO;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this.vx = param4;
         this.vy = param5;
         this.val.htmlText = String(param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         this.x += this.vx;
         this.y -= this.vy;
         this.vy -= 0.5;
         this.lifeSpan = Math.max(this.lifeSpan - 1,0);
         if(this.lifeSpan <= 0)
         {
            this.destroy();
         }
      }
   }
}

