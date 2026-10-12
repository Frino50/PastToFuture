package Game.System.GameObject.Spell
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class SpellMeteor extends MovieClip
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var bSys:*;
      
      private var _is_paused:Boolean = false;
      
      private var _delay:Boolean = true;
      
      private var _delay_counter:int = 0;
      
      private var damage:int = 800;
      
      private var effect:String = "fly";
      
      private var elemental:String = "fire";
      
      private var impact:Number = 0.8;
      
      private var push:Number = 2;
      
      private var fatality:Number = 0.5;
      
      private var friction:Number = 1.02;
      
      private var vx:Number = 0;
      
      private var vy:Number = 0;
      
      public function SpellMeteor()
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
      
      public function init(param1:*, param2:*, param3:int = 0, param4:Number = 1, param5:int = 0) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.bSys = param2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param3 - 300 + Math.random() * 600;
         this.y = -200;
         this.scaleX = this.scaleY = param4;
         var _loc6_:Number = param3 - this.x;
         var _loc7_:Number = this.bSys.bgMgr.getFloorY(this.x) - this.y;
         var _loc8_:* = 10 + Math.random() * 20;
         var _loc9_:Number = Math.atan2(_loc7_,_loc6_);
         this.vx = Math.cos(_loc9_) * _loc8_;
         this.vy = Math.sin(_loc9_) * _loc8_;
         this.gotoAndStop(1);
         this.visible = false;
         this._delay = true;
         this._delay_counter = param5;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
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
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         if(this._delay)
         {
            this._delay_counter = Math.max(this._delay_counter - 1,0);
            if(this._delay_counter <= 0)
            {
               this._delay = false;
               this.visible = true;
               this.gotoAndPlay(1);
               this.mGF.soundMgr.playSoundEffect("se_meteor",0.5);
            }
            return;
         }
         if(this.currentLabel != "destroy")
         {
            if(this.y > this.bSys.bgMgr.getFloorY(this.x) - 20)
            {
               this.gotoAndPlay("destroy");
               this.mGF.soundMgr.playSoundEffect("hit_meteor",1);
               this.rotation = 0;
            }
            else
            {
               this.vx *= this.friction;
               this.vy *= this.friction;
               this.x += this.vx;
               this.y += this.vy;
               this.rotation = Math.atan2(this.vy,this.vx) * 180 / Math.PI;
            }
         }
         if(this.currentFrame == 16 || this.currentFrame == 19 || this.currentFrame == 22 || this.currentFrame == 25 || this.currentFrame == 28 || this.currentFrame == 31)
         {
            _loc1_ = 0;
            _loc2_ = int(this.mGF.contUNIT.numChildren);
            _loc4_ = 0;
            while(_loc4_ < _loc2_)
            {
               _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
               if(_loc3_.isKOED() == false && _loc3_.getAlignment() == "enemy")
               {
                  if(this.boxHit.hitTestObject(_loc3_.boxBody))
                  {
                     _loc3_.setDamageHit(this.damage * 0.2,this.effect,this.elemental,this.impact,this.push,this.fatality);
                     if(++_loc1_ > 10)
                     {
                        break;
                     }
                  }
               }
               _loc4_++;
            }
            if(_loc1_ > 0)
            {
               this.mGF.soundMgr.playSoundEffect("hit_strike",0.5);
            }
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            this.update();
         }
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
         }
      }
   }
}

