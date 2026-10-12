package Game.Manager.Effect.Hit
{
   import flash.display.Sprite;
   import flash.events.Event;
   
   public class BodyPart extends Sprite
   {
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var _friction:Number = 0.98;
      
      private var _gravity:Number = 0.3;
      
      private var _vx:Number = 0;
      
      private var _vy:Number = 0;
      
      private var _vr:Number = 0;
      
      private var _floor:Number = 550;
      
      private var splashBlood:Boolean = false;
      
      public function BodyPart()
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
         this.dispCont = this.mGF.contEFFECT;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this._vx = -2 + Math.random() * 4;
         this._vy = -(6 + Math.random() * 3);
         this._vr = 20 + Math.random() * 10;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         if(this.y > this._floor)
         {
            this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
            this.destroy();
         }
         else
         {
            this._vx *= this._friction;
            this._vy += this._gravity;
            this._vr *= this._friction;
            this.x += this._vx;
            this.y += this._vy;
            this.rotation += this._vr;
         }
      }
   }
}

