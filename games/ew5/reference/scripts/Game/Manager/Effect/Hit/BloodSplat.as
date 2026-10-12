package Game.Manager.Effect.Hit
{
   import flash.display.Sprite;
   import flash.events.Event;
   
   public class BloodSplat extends Sprite
   {
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var _life_span:int = 150;
      
      public function BloodSplat()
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
      
      public function init(param1:*, param2:int = 0, param3:int = 0) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contBLOODSPLAT;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this._life_span = Math.random() * 100 + 100;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         this._life_span = Math.max(this._life_span - 1,0);
         if(this._life_span <= 0)
         {
            this.destroy();
         }
      }
   }
}

