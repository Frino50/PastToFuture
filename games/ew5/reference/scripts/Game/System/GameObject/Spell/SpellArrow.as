package Game.System.GameObject.Spell
{
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.events.Event;
   
   public class SpellArrow extends Sprite
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var bSys:*;
      
      private var _is_paused:Boolean = false;
      
      private var damage:int = 20;
      
      private var impact:int = 0;
      
      private var push:int = 0;
      
      private var fatality:int = 0;
      
      private var hitEffect:int = 0;
      
      private var elemental:int = 0;
      
      private var friction:Number = 1.02;
      
      private var gravity:Number = 0.3;
      
      private var vx:Number = 0;
      
      private var vy:Number = 0;
      
      private var vr:Number = 0;
      
      private var lifeSpan:int = 120;
      
      public function SpellArrow()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.groundHandle);
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
      }
      
      public function init(param1:*, param2:*, param3:int = 0) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.bSys = param2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param3 - 100 - this.bSys.bgMgr.getFloorY(this.x);
         this.y = -50 - Math.random() * 100;
         this.vx = 10 + Math.random() * 10;
         this.vy = 10 + Math.random() * 10;
         this.lifeSpan = (20 + Math.random() * 20) * 24;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function ground() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.addEventListener(Event.ENTER_FRAME,this.groundHandle,false,0,true);
         this.lifeSpan = 50 + Math.random() * 50;
         this.y = this.bSys.bgMgr.getFloorY(this.x);
      }
      
      private function groundHandle(param1:Event) : void
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         this.lifeSpan = Math.max(this.lifeSpan - 1,0);
         if(this.lifeSpan <= 0)
         {
            this.destroy();
         }
      }
      
      private function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
         }
         return this._is_paused;
      }
      
      private function update() : *
      {
         var _loc2_:* = undefined;
         var _loc3_:* = undefined;
         if(this.y > this.bSys.bgMgr.getFloorY(this.x) - 20)
         {
            this.ground();
            return;
         }
         this.vx *= this.friction;
         this.vy *= this.friction;
         this.x += this.vx;
         this.y += this.vy;
         this.rotation = Math.atan2(this.vy,this.vx) * 180 / Math.PI;
         var _loc1_:int = int(this.mGF.contUNIT.numChildren);
         _loc3_ = 0;
         while(_loc3_ < _loc1_)
         {
            _loc2_ = this.mGF.contUNIT.getChildAt(_loc3_);
            if(_loc2_.isKOED() == false && _loc2_.getAlignment() == "enemy")
            {
               if(this.boxHit.hitTestObject(_loc2_.boxBody))
               {
                  _loc2_.setDamageHit(this.damage,this.hitEffect,this.elemental,1,0,0);
                  this.destroy();
                  return;
               }
            }
            _loc3_++;
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            this.update();
         }
      }
   }
}

