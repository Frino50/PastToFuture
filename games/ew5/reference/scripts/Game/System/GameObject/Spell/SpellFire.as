package Game.System.GameObject.Spell
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class SpellFire extends MovieClip
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:* = null;
      
      private var bSys:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var _delay:Boolean = true;
      
      private var _delay_counter:int = 0;
      
      private var damage:int = 500;
      
      private var effect:String = "fly";
      
      private var elemental:String = "fire";
      
      private var impact:Number = 0.8;
      
      private var push:Number = 2;
      
      private var fatality:Number = 0.5;
      
      public function SpellFire()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.bSys = null;
         this.mGF = null;
         trace("fire destroy !!=");
      }
      
      public function init(param1:*, param2:int = 0, param3:int = 0, param4:Number = 1, param5:int = 0) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this.scaleX = this.scaleY = param4;
         this.gotoAndStop(1);
         this.visible = false;
         this._delay = true;
         this._delay_counter = param5;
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
               this.mGF.soundMgr.playSoundEffect("se_fire",1);
               this.visible = true;
               this.gotoAndPlay(1);
            }
            return;
         }
         if(this.currentFrame == 17 || this.currentFrame == 23 || this.currentFrame == 28 || this.currentFrame == 33)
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
                     _loc3_.setDamageHit(this.damage * 0.3,this.effect,this.elemental,this.impact,this.push,this.fatality);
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

