package Game.System.GameObject.Spell
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class SpellTornado extends MovieClip
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:* = null;
      
      private var bSys:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var _life_span:int = 120;
      
      private var _friction:Number = 0.98;
      
      private var _vx:Number = 4;
      
      private var damage:int = 120;
      
      private var effect:String = "fly";
      
      private var elemental:String = "";
      
      private var impact:Number = 0.8;
      
      private var push:Number = 2;
      
      private var fatality:Number = 0.5;
      
      public function SpellTornado()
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
         trace("tornado destroy !!=");
      }
      
      public function init(param1:*, param2:int = 0, param3:int = 0, param4:Number = 1) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this.scaleX = this.scaleY = param4;
         this.gotoAndPlay(1);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.mGF.soundMgr.playSoundEffect("se_tornado",1);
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
         this._life_span = Math.max(this._life_span - 1,0);
         if(this._life_span <= 0)
         {
            if(this.currentLabel != "destroy")
            {
               this.gotoAndPlay("destroy");
            }
         }
         if(this.currentFrame == 20)
         {
            this.mGF.soundMgr.playSoundEffect("se_tornado2",1);
         }
         if(this.currentFrame >= 19)
         {
            this.x += this._vx;
            this._vx *= this._friction;
         }
         if(this.currentFrame == 29 || this.currentFrame == 33)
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
                     _loc3_.setDamageHit(this.damage * 0.5,this.effect,this.elemental,this.impact,this.push,this.fatality);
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

