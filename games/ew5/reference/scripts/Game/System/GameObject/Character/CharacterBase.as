package Game.System.GameObject.Character
{
   import Game.System.StatDef.*;
   import flash.display.DisplayObject;
   import flash.display.MovieClip;
   import flash.geom.ColorTransform;
   
   public class CharacterBase extends MovieClip
   {
      
      public var mGF:*;
      
      public var bSys:*;
      
      public var dispCont:*;
      
      public var clip:*;
      
      public var clipHealth:*;
      
      private var colorTransformDefault:ColorTransform = new ColorTransform(1,1,1,1,0,0,0,0);
      
      private var colorTransformBurn:ColorTransform = new ColorTransform(1,1,1,1,120,30,0,0);
      
      private var colorTransformPoison:ColorTransform = new ColorTransform(1,1,1,1,30,0,120,0);
      
      private var colorTransformFreeze:ColorTransform = new ColorTransform(1,1,1,1,0,60,180,0);
      
      private var colorTransformShock:ColorTransform = new ColorTransform(1,1,1,1,90,180,30,0);
      
      private var colorTransformRage:ColorTransform = new ColorTransform(1,1,1,1,30,0,0,0);
      
      private var colorTransformShield:ColorTransform = new ColorTransform(1,1,1,1,30,30,10,0);
      
      private var colorTransformRegen:ColorTransform = new ColorTransform(1,1,1,1,0,30,0,0);
      
      private var type:String = "unit";
      
      private var name_id:String = "";
      
      private var alignment:String = "ally";
      
      private var rank:int = 0;
      
      private var health:int = 10;
      
      private var health_max:int = 10;
      
      private var health_regen:Number = 0;
      
      private var attack:int = 0;
      
      private var attack_building:int = 0;
      
      private var attack_type:String = "";
      
      private var attack_elemental:String = "";
      
      private var attack_target_alignment:String = "normal";
      
      private var reduce_damage:Number = 0;
      
      private var resist_strike:int = 0;
      
      private var resist_slash:int = 0;
      
      private var resist_pierce:int = 0;
      
      private var resist_magic:int = 0;
      
      private var guard_stun:Number = 0;
      
      private var guard_burn:Number = 0;
      
      private var guard_freeze:Number = 0;
      
      private var guard_shock:Number = 0;
      
      private var guard_poison:Number = 0;
      
      private var guard_fly:Number = 0;
      
      private var guard_fatality:Number = 0;
      
      private var speed:Number = 1;
      
      private var wait_action:Number = 2;
      
      private var wait_spawn:Number = 2;
      
      private var enable_hit:Boolean = true;
      
      private var enable_move:Boolean = true;
      
      private var blood_color:String = "red";
      
      private var unit_size:String = "medium";
      
      private var _invert_x:int = 1;
      
      private var _vx:Number = 0;
      
      private var _vy:Number = 0;
      
      private var _vr:Number = 0;
      
      private var _scale:Number = 1;
      
      private var _state:String = "";
      
      private var _unit_group:int = 0;
      
      private var _friction:Number = 0.3;
      
      private var _gravity:Number = 0.9;
      
      private var _y_floor:int = 400;
      
      private var _x_move_pos:int = 400;
      
      private var _x_move_target_pos:int = 400;
      
      private var _is_paused:Boolean = false;
      
      private var _border_x:int = 0;
      
      private var _timer_regen_counter:int = 0;
      
      private var _timer_regen_counter2:int = 0;
      
      private var _damage_burn:int = 1;
      
      private var _damage_poison:int = 1;
      
      private var _lock_rage:Boolean = false;
      
      private var _lock_shield:Boolean = false;
      
      private var _lock_regen:Boolean = false;
      
      private var _lock_burn:Boolean = false;
      
      private var _lock_poison:Boolean = false;
      
      private var _timer_burn:int = 0;
      
      private var _timer_freeze:int = 0;
      
      private var _timer_shock:int = 0;
      
      private var _timer_poison:int = 0;
      
      private var _timer_stop:int = 0;
      
      private var _timer_regen:int = 0;
      
      private var _timer_rage:int = 0;
      
      private var _timer_shield:int = 0;
      
      private var _timer_wait_action:int = 0;
      
      public function CharacterBase()
      {
         super();
      }
      
      public function setup(param1:*, param2:*, param3:*, param4:*, param5:int = 0, param6:String = "unit", param7:String = "ally") : *
      {
         this.mGF = param2;
         this.bSys = param3;
         this.clip = param1;
         this.name_id = param4.name_id;
         this.rank = param4.rank;
         this.health = this.health_max = param4.health;
         this.health_regen = param4.health_regen;
         this.attack = param4.attack;
         this.attack_building = param4.attack_building;
         this.attack_type = param4.attack_type;
         this.attack_elemental = param4.attack_elemental;
         this.attack_target_alignment = param4.attack_target_alignment;
         this.reduce_damage = param4.reduce_damage;
         this.resist_strike = param4.resist_strike;
         this.resist_slash = param4.resist_slash;
         this.resist_pierce = param4.resist_pierce;
         this.resist_magic = param4.resist_magic;
         this.guard_stun = param4.guard_stun;
         this.guard_burn = param4.guard_burn;
         this.guard_freeze = param4.guard_freeze;
         this.guard_shock = param4.guard_shock;
         this.guard_poison = param4.guard_poison;
         this.guard_fly = param4.guard_fly;
         this.guard_fatality = param4.guard_fatality;
         this.speed = param4.speed + Math.random() * 0.5;
         this.wait_action = param4.wait_action;
         this.wait_spawn = param4.wait_spawn;
         this.enable_hit = param4.enable_hit;
         this.enable_move = param4.enable_move;
         this.blood_color = param4.blood_color;
         this.unit_size = param4.unit_size;
         this.dispCont = this.mGF.contUNIT;
         this.dispCont.addChild(this.clip);
         this.clip.gotoAndPlay(1);
         this.type = param6;
         this.alignment = param7;
         this.clip.x = this._x_move_pos = this._x_move_target_pos = param5;
         this.clip.y = this._y_floor = this.bSys.bgMgr.getFloorY() - Math.random() * 20;
         if(this.type == "object")
         {
            this.clip.y = this._y_floor = this.bSys.bgMgr.getFloorY() - 20 - Math.random() * 5;
         }
         this.sortUnitObjectDepth();
         if(this.unit_size == "small")
         {
            this._friction = 0.98;
            this._gravity = 0.32;
         }
         else if(this.unit_size == "medium")
         {
            this._friction = 0.75;
            this._gravity = 0.4;
         }
         else if(this.unit_size == "big")
         {
            this._friction = 0.5;
            this._gravity = 1;
         }
         else if(this.unit_size == "huge")
         {
            this._friction = 0.25;
            this._gravity = 1;
         }
         this.clip.transform.colorTransform = this.colorTransformDefault;
         this.showHealthBar();
         this._state = "idle";
         if(this.alignment == "ally")
         {
            this.faceRight();
         }
         else
         {
            this.faceLeft();
         }
         this.adjustBorderUnit(this.clip);
         if(this.type == "object")
         {
            this.adjustBorderAllUnit();
         }
         if(this.type == "boss")
         {
            this.guard_stun = 999;
            this.guard_burn = 999;
            this.guard_freeze = 999;
            this.guard_shock = 999;
            this.guard_poison = 999;
            this.guard_fly = 999;
            this.guard_fatality = 999;
         }
      }
      
      public function remove() : *
      {
         if(this.type == "object")
         {
            this.adjustBorderAllUnit();
         }
         this.removeHealthBar();
         this.dispCont.removeChild(this.clip);
         this.dispCont = null;
         this.mGF = null;
         trace("character destroyed !!");
      }
      
      public function setPosition(param1:int = 0, param2:int = 0) : *
      {
         this.clip.x = this._x_move_pos = this._x_move_target_pos = param1;
         if(param2 < this._y_floor)
         {
            this.clip.y = param2;
            this._state = "hit";
         }
         else
         {
            this.clip.y = this._y_floor;
            this.clip.gotoAndPlay("standby");
         }
         this.adjustBorderUnit(this.clip);
         if(this.type == "object")
         {
            this.adjustBorderAllUnit();
         }
      }
      
      public function setScaleMult(param1:Number = 1) : *
      {
         this.clip.scaleX *= param1;
         this.clip.scaleY *= param1;
      }
      
      public function setGroup(param1:int = 0) : *
      {
         this._unit_group = param1;
      }
      
      public function setState(param1:String = "") : *
      {
         this._state = param1;
      }
      
      public function setHealth(param1:int = 100) : *
      {
         if(param1 != 0)
         {
            this.health = this.health_max = param1;
         }
      }
      
      public function setAttack(param1:int = 100) : *
      {
         if(param1 != 0)
         {
            this.attack = param1;
         }
      }
      
      public function setElement(param1:String = "") : *
      {
         if(param1 != "")
         {
            this.attack_elemental = param1;
         }
      }
      
      public function setSpeed(param1:Number = 1) : *
      {
         this.speed = param1;
      }
      
      public function setEnableHit(param1:Boolean = true) : *
      {
         this.enable_hit = param1;
      }
      
      public function setEnableMove(param1:Boolean = true) : *
      {
         this.enable_move = param1;
      }
      
      public function setDashMove(param1:Number = 0) : *
      {
         if(this.isFaceLeft())
         {
            this.clip.x -= param1;
         }
         else
         {
            this.clip.x += param1;
         }
      }
      
      public function setDamage(param1:int = 0) : *
      {
         this.health = Math.max(this.health - param1,0);
         if(this.health <= 0)
         {
            if(this.alignment == "ally")
            {
               if(this.type == "hero" || this.type == "boss")
               {
                  this.mGF.soundMgr.playSoundEffect("hit_slayhero",0.8);
               }
            }
            else if(this.alignment == "enemy")
            {
               if(this.type == "hero" || this.type == "boss")
               {
                  this.mGF.soundMgr.playSoundEffect("hit_slayhero2",0.8);
               }
            }
         }
      }
      
      public function setDamageHit(param1:int = 0, param2:String = "stun", param3:String = "", param4:Number = 0, param5:Number = 0, param6:Number = 0) : *
      {
         var _loc7_:int = param1 + Math.random() * 10;
         var _loc8_:Number = param4;
         var _loc9_:Number = 1 + Math.random() * param5;
         var _loc10_:Number = param6;
         var _loc11_:String = "stun";
         var _loc12_:String = param3;
         if(Math.random() <= 0.05)
         {
            _loc7_ *= 2;
         }
         if(_loc7_ >= 0)
         {
            this.setDamage(_loc7_);
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("-" + _loc7_),"");
            _loc10_ = Math.max(_loc10_ - this.getGuardEffect("fatality"),0);
            _loc11_ = param2;
            _loc8_ = Math.max(_loc8_ - this.getGuardEffect(_loc11_),0);
            if(Math.random() <= _loc8_)
            {
               this.setHitState(_loc11_,_loc9_,_loc10_);
            }
            else if(_loc11_ == "fly")
            {
               _loc11_ = "stun";
               if(Math.random() <= _loc8_)
               {
                  this.setHitState(_loc11_,_loc9_,_loc10_);
               }
            }
            else
            {
               this.setHitState("",_loc9_,_loc10_);
            }
            this.setEffect("blood");
            if(Math.random() > this.getGuardEffect(_loc12_))
            {
               if(_loc12_ == "fire")
               {
                  this.setFlagBurn(_loc7_ * 0.2);
               }
               else if(_loc12_ == "ice")
               {
                  this.setFlagFreeze();
               }
               else if(_loc12_ == "thunder")
               {
                  this.setFlagShock();
               }
               else if(_loc12_ == "poison")
               {
                  this.setFlagPoison(_loc7_ * 0.2);
               }
            }
            this.commandAI();
         }
      }
      
      public function setRecover(param1:int = 0) : *
      {
         this.health = Math.min(this.health + param1,this.health_max);
      }
      
      public function setHitRegen(param1:int = 0) : Boolean
      {
         var _loc5_:* = undefined;
         var _loc6_:* = undefined;
         var _loc2_:int = 0;
         var _loc3_:int = 0;
         var _loc4_:int = int(this.mGF.contUNIT.numChildren);
         _loc6_ = 0;
         while(_loc6_ < _loc4_)
         {
            _loc5_ = this.mGF.contUNIT.getChildAt(_loc6_);
            if(this.clip != _loc5_)
            {
               if(_loc5_.isTypeAs("object") == false && _loc5_.getAlignment() == this.alignment)
               {
                  if(this.clip.boxHit.hitTestObject(_loc5_.boxBody))
                  {
                     _loc3_ = param1 + param1 * -0.1 + param1 * Math.random() * 0.2;
                     _loc5_.setDamageHeal(_loc3_);
                     _loc2_++;
                  }
               }
            }
            _loc6_++;
         }
         if(_loc2_ > 0)
         {
            return true;
         }
         return false;
      }
      
      public function setHitTest(param1:* = null, param2:* = null, param3:int = 3, param4:Number = 1, param5:String = "stun", param6:Number = 0, param7:Number = 0, param8:Number = 0) : Boolean
      {
         var _loc24_:* = undefined;
         var _loc25_:* = undefined;
         if(param1 == null)
         {
            return false;
         }
         var _loc9_:* = param1;
         var _loc10_:* = param2;
         var _loc11_:String = _loc9_.getAlignment();
         var _loc12_:int = _loc9_.getDamage() * param4;
         var _loc13_:int = _loc9_.getDamageBuilding() * param4;
         var _loc14_:String = _loc9_.getDamageType();
         var _loc15_:String = _loc9_.getElementalAdd();
         var _loc16_:int = param3;
         var _loc17_:String = param5;
         var _loc18_:Number = param6;
         var _loc19_:Number = param7;
         var _loc20_:Number = param8;
         var _loc21_:int = 0;
         var _loc22_:int = 0;
         var _loc23_:int = int(this.mGF.contUNIT.numChildren);
         _loc25_ = 0;
         while(_loc25_ < _loc23_)
         {
            _loc24_ = this.mGF.contUNIT.getChildAt(_loc25_);
            if(this.clip != _loc24_)
            {
               if(_loc24_.isEnableHit(_loc9_))
               {
                  if(_loc24_.boxBody.hitTestObject(_loc10_))
                  {
                     if(_loc24_.isTypeAs("object"))
                     {
                        _loc21_ = _loc12_ + _loc13_ + Math.random() * 10;
                     }
                     else
                     {
                        _loc21_ = _loc12_ + Math.random() * 10;
                     }
                     _loc21_ -= _loc21_ * _loc24_.getResistanceMult(_loc14_);
                     _loc21_ -= _loc21_ * _loc24_.getReduceDamageMult();
                     if(_loc24_.isStatusActive("shield"))
                     {
                        _loc21_ *= 0.5;
                     }
                     if(Math.random() <= 0.05)
                     {
                        _loc21_ *= 2;
                     }
                     if(_loc21_ >= 0)
                     {
                        _loc24_.setDamage(_loc21_);
                        _loc24_.setHitDamageText(_loc24_.x,_loc24_.y - _loc24_.boxBody.height,String("-" + _loc21_),"");
                        if(this.clip.x > _loc24_.x)
                        {
                           _loc19_ = -_loc19_;
                        }
                        _loc20_ = Math.max(_loc20_ - _loc24_.getGuardEffect("fatality"),0);
                        _loc17_ = param5;
                        _loc18_ = Math.max(_loc18_ - _loc24_.getGuardEffect(_loc17_),0);
                        if(Math.random() <= _loc18_)
                        {
                           _loc24_.setHitState(_loc17_,_loc19_,_loc20_);
                        }
                        else if(_loc17_ == "fly")
                        {
                           _loc17_ = "stun";
                           if(Math.random() <= _loc18_)
                           {
                              _loc24_.setHitState(_loc17_,_loc19_,_loc20_);
                           }
                        }
                        else
                        {
                           _loc24_.setHitState("",_loc19_,_loc20_);
                        }
                        _loc24_.setEffect("blood");
                        if(Math.random() > _loc24_.getGuardEffect(_loc15_))
                        {
                           if(_loc15_ == "fire")
                           {
                              _loc24_.setFlagBurn(_loc21_ * 0.2);
                           }
                           else if(_loc15_ == "ice")
                           {
                              _loc24_.setFlagFreeze();
                           }
                           else if(_loc15_ == "thunder")
                           {
                              _loc24_.setFlagShock();
                           }
                           else if(_loc15_ == "poison")
                           {
                              _loc24_.setFlagPoison(_loc21_ * 0.2);
                           }
                           else if(_loc15_ == "dark")
                           {
                              if(_loc24_.isTypeAs("object") == false)
                              {
                                 _loc22_ += _loc21_ * 0.2;
                              }
                           }
                        }
                        _loc24_.commandAI();
                     }
                     _loc16_ = Math.max(_loc16_ - 1,0);
                     if(_loc16_ <= 0)
                     {
                        break;
                     }
                  }
               }
            }
            _loc25_++;
         }
         if(_loc22_ > 0)
         {
            _loc9_.setDamageHeal(_loc22_);
         }
         if(_loc16_ < param3)
         {
            return true;
         }
         return false;
      }
      
      public function setHitState(param1:String = "", param2:Number = 0, param3:Number = 0) : *
      {
         if(this.enable_hit)
         {
            if(this.health <= 0)
            {
               if(Math.random() <= param3)
               {
                  this._state = "destroy";
                  this.setEffect("bloodexplode");
                  this.mGF.effectMgr.bodyBreakPart(this.name_id,this.clip.x,this.clip.y);
               }
            }
            else if(param1 == "stun")
            {
               this._vx = param2;
               this._state = "hit";
               this.clip.gotoAndPlay("hit");
            }
            else if(param1 == "fly")
            {
               this._state = "hit";
               this._vx = -1 + Math.random() * 2 + param2;
               this._vy = -(8 + Math.random() * 2 + Math.abs(param2));
               this._vr = -10 + Math.random() * 20;
               this.clip.y += this._vy;
               this.clip.gotoAndPlay("fly");
            }
         }
      }
      
      public function setHitDamageText(param1:int = 0, param2:int = 0, param3:String = "", param4:String = "") : *
      {
         var _loc5_:* = undefined;
         if(param4 == "burn")
         {
            _loc5_ = new damage_burn_mc();
         }
         else if(param4 == "poison")
         {
            _loc5_ = new damage_poison_mc();
         }
         else if(param4 == "heal")
         {
            _loc5_ = new damage_heal_mc();
         }
         else if(param4 == "freeze")
         {
            _loc5_ = new damage_freeze_mc();
         }
         else if(param4 == "shock")
         {
            _loc5_ = new damage_shock_mc();
         }
         else
         {
            _loc5_ = new damage_mc();
         }
         _loc5_.initialise(this.mGF,param1,param2,-0.5 + Math.random(),3 + Math.random(),param3);
      }
      
      public function setEffect(param1:String = "", param2:int = 0, param3:int = 0) : *
      {
         var _loc4_:int = 20 + Math.random() * Math.min(50,this.clip.height - 20);
         if(param1 == "blood")
         {
            if(Math.random() < 0.3)
            {
               if(this.isFaceLeft())
               {
                  this.mGF.effectMgr.bloodSpurt(this.blood_color,this.clip.x,this.clip.y - _loc4_,-1,this.clip);
               }
               else
               {
                  this.mGF.effectMgr.bloodSpurt(this.blood_color,this.clip.x,this.clip.y - _loc4_,1,this.clip);
               }
            }
            else if(this.isFaceLeft())
            {
               this.mGF.effectMgr.bloodSpurt2(this.blood_color,this.clip.x,this.clip.y - _loc4_,-1,this.clip);
            }
            else
            {
               this.mGF.effectMgr.bloodSpurt2(this.blood_color,this.clip.x,this.clip.y - _loc4_,1,this.clip);
            }
            if(this.clip.currentLabel != "fly")
            {
               this.mGF.effectMgr.bloodSplat(this.blood_color,this.clip.x,this._y_floor);
            }
         }
         else if(param1 == "bloodsplat")
         {
            if(this.clip.currentLabel != "fly")
            {
               this.mGF.effectMgr.bloodSplat(this.blood_color,this.clip.x,this._y_floor);
            }
         }
         else if(param1 == "bloodexplode")
         {
            if(this.clip.currentLabel != "fly")
            {
               this.mGF.effectMgr.bloodExplode(this.blood_color,this.clip.x,this.clip.y - this.clip.height * 0.5);
            }
         }
         else if(param1 == "spawn")
         {
            this.mGF.effectMgr.spawnEffect(this.clip.x,this.clip.y,1);
         }
      }
      
      public function setDamageBurn(param1:int = 0) : *
      {
         this.setDamage(param1);
         this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("-" + param1),"burn");
      }
      
      public function setDamagePoison(param1:int = 0) : *
      {
         this.setDamage(param1);
         this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("-" + param1),"poison");
      }
      
      public function setDamageHeal(param1:int = 0) : *
      {
         this.setRecover(param1);
         this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("+" + param1),"heal");
      }
      
      public function setFlagBurn(param1:int = 1) : *
      {
         if(this.type == "object")
         {
            return;
         }
         if(this._timer_burn <= 0)
         {
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("BURN"),"burn");
         }
         this._damage_burn = param1;
         this._timer_burn = 20 * 24;
         this._timer_poison = 0;
         this._timer_freeze = 0;
         this._timer_shock = 0;
      }
      
      public function setFlagPoison(param1:int = 1) : *
      {
         if(this.type == "object")
         {
            return;
         }
         if(this._timer_poison <= 0)
         {
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("POISON"),"poison");
         }
         this._damage_poison = param1;
         this._timer_poison = 20 * 24;
         this._timer_burn = 0;
         this._timer_freeze = 0;
         this._timer_shock = 0;
      }
      
      public function setFlagFreeze() : *
      {
         if(this.type == "object")
         {
            return;
         }
         if(this._timer_freeze <= 0)
         {
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("FREEZE"),"freeze");
         }
         this._timer_freeze = 5 * 24;
         this._timer_burn = 0;
         this._timer_poison = 0;
         this._timer_shock = 0;
         this._state = "hit";
      }
      
      public function setFlagShock() : *
      {
         if(this.type == "object")
         {
            return;
         }
         if(this._timer_shock <= 0)
         {
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("STUN"),"shock");
         }
         this._timer_shock = 5 * 24;
         this._timer_burn = 0;
         this._timer_poison = 0;
         this._timer_freeze = 0;
         this._state = "hit";
      }
      
      public function setFlagRage() : *
      {
         if(this.type == "object")
         {
            return;
         }
         if(this._timer_rage <= 0)
         {
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("RAGE"),"burn");
         }
         this._timer_rage = 30 * 24;
         this._timer_shield = 0;
         this._timer_regen = 0;
      }
      
      public function setFlagShield() : *
      {
         if(this.type == "object")
         {
            return;
         }
         if(this._timer_shield <= 0)
         {
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("SHIELD"),"shock");
         }
         this._timer_shield = 30 * 24;
         this._timer_rage = 0;
         this._timer_regen = 0;
      }
      
      public function setFlagRegen() : *
      {
         if(this.type == "object")
         {
            return;
         }
         if(this._timer_regen <= 0)
         {
            this.setHitDamageText(this.clip.x,this.clip.y - this.clip.boxBody.height,String("REGEN"),"heal");
         }
         this._timer_regen = 30 * 24;
         this._timer_rage = 0;
         this._timer_shield = 0;
      }
      
      public function setLockStatus(param1:String = "") : *
      {
         this._lock_rage = false;
         this._lock_shield = false;
         this._lock_regen = false;
         this._lock_burn = false;
         this._lock_poison = false;
         if(param1 == "rage")
         {
            this._lock_rage = false;
         }
         if(param1 == "shield")
         {
            this._lock_shield = false;
         }
         if(param1 == "regen")
         {
            this._lock_regen = false;
         }
         if(param1 == "burn")
         {
            this._lock_burn = false;
         }
         if(param1 == "poison")
         {
            this._lock_poison = false;
         }
      }
      
      public function setDead() : *
      {
         this.health = 0;
         this._state = "hit";
      }
      
      public function setWin() : *
      {
         this._state = "win";
      }
      
      public function setBorder(param1:int = 0) : *
      {
         this._border_x = param1;
         trace("BORDER X = " + this._border_x);
      }
      
      public function getAlignment() : String
      {
         return this.alignment;
      }
      
      public function getGroup() : int
      {
         return this._unit_group;
      }
      
      public function getLifePercentage() : Number
      {
         return this.health / this.health_max;
      }
      
      public function getLifeMax() : Number
      {
         return this.health_max;
      }
      
      public function getDamage() : int
      {
         if(this._timer_rage > 0)
         {
            return this.attack + this.attack * 0.5;
         }
         return this.attack;
      }
      
      public function getDamageBuilding() : int
      {
         return this.attack_building;
      }
      
      public function getDamageType() : String
      {
         return this.attack_type;
      }
      
      public function getElementalAdd() : String
      {
         return this.attack_elemental;
      }
      
      public function getReduceDamageMult() : Number
      {
         return this.reduce_damage;
      }
      
      public function getResistanceMult(param1:String = "") : Number
      {
         var _loc2_:Number = 0;
         if(param1 == "strike")
         {
            _loc2_ = this.resist_strike;
         }
         if(param1 == "slash")
         {
            _loc2_ = this.resist_slash;
         }
         if(param1 == "pierce")
         {
            _loc2_ = this.resist_pierce;
         }
         if(param1 == "magic")
         {
            _loc2_ = this.resist_magic;
         }
         if(_loc2_ == 2)
         {
            _loc2_ = 1;
         }
         if(_loc2_ == 1)
         {
            _loc2_ = 0.5;
         }
         if(_loc2_ == 0)
         {
            _loc2_ = 0;
         }
         if(_loc2_ == -1)
         {
            _loc2_ = -0.5;
         }
         if(_loc2_ == -2)
         {
            _loc2_ = -1;
         }
         return _loc2_;
      }
      
      public function getGuardEffect(param1:String = "") : Number
      {
         if(param1 == "stun")
         {
            return this.guard_stun;
         }
         if(param1 == "burn")
         {
            return this.guard_burn;
         }
         if(param1 == "freeze")
         {
            return this.guard_freeze;
         }
         if(param1 == "shock")
         {
            return this.guard_shock;
         }
         if(param1 == "poison")
         {
            return this.guard_poison;
         }
         if(param1 == "fly")
         {
            return this.guard_fly;
         }
         if(param1 == "fatality")
         {
            return this.guard_fatality;
         }
         if(param1 == "fire")
         {
            return this.guard_burn;
         }
         if(param1 == "ice")
         {
            return this.guard_freeze;
         }
         if(param1 == "thunder")
         {
            return this.guard_shock;
         }
         return 0;
      }
      
      public function getTargetInSightRange() : int
      {
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         var _loc1_:int = 100;
         var _loc2_:int = int(this.mGF.contUNIT.numChildren);
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
            if(this.clip != _loc3_)
            {
               if(_loc3_.isEnableHit(this.clip))
               {
                  if(Math.abs(this._x_move_target_pos - _loc3_.x) <= _loc1_)
                  {
                     return _loc3_.x;
                  }
               }
            }
            _loc4_++;
         }
         return 0;
      }
      
      public function getTargetInHitBox() : int
      {
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         var _loc1_:int = 100;
         var _loc2_:int = int(this.mGF.contUNIT.numChildren);
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
            if(this.clip != _loc3_)
            {
               if(_loc3_.isEnableHit(this.clip))
               {
                  if(this.clip.boxHit.hitTestObject(_loc3_.boxBody))
                  {
                     return _loc3_.x;
                  }
               }
            }
            _loc4_++;
         }
         return 0;
      }
      
      public function getTargetChildInHitBox() : Object
      {
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         var _loc1_:int = 100;
         var _loc2_:int = int(this.mGF.contUNIT.numChildren);
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
            if(this.clip != _loc3_)
            {
               if(_loc3_.isEnableHit(this.clip))
               {
                  if(this.clip.boxHit.hitTestObject(_loc3_.boxBody))
                  {
                     return _loc3_;
                  }
               }
            }
            _loc4_++;
         }
         return null;
      }
      
      public function getTargetAlignment() : String
      {
         return this.attack_target_alignment;
      }
      
      public function getPlayerHeroPosition() : int
      {
         var _loc2_:* = undefined;
         var _loc3_:* = undefined;
         var _loc1_:int = int(this.mGF.contUNIT.numChildren);
         _loc3_ = 0;
         while(_loc3_ < _loc1_)
         {
            _loc2_ = this.mGF.contUNIT.getChildAt(_loc3_);
            if(this.clip != _loc2_)
            {
               if(_loc2_.getAlignment() == "ally")
               {
                  if(_loc2_.isTypeAs("hero"))
                  {
                     return int(_loc2_.x);
                  }
               }
            }
            _loc3_++;
         }
         return 0;
      }
      
      public function getEnemyBossPosition() : int
      {
         var _loc2_:* = undefined;
         var _loc3_:* = undefined;
         var _loc1_:int = int(this.mGF.contUNIT.numChildren);
         _loc3_ = 0;
         while(_loc3_ < _loc1_)
         {
            _loc2_ = this.mGF.contUNIT.getChildAt(_loc3_);
            if(this.clip != _loc2_)
            {
               if(_loc2_.getAlignment() == "enemy")
               {
                  if(_loc2_.isTypeAs("boss"))
                  {
                     return int(_loc2_.x);
                  }
               }
            }
            _loc3_++;
         }
         return 0;
      }
      
      public function isEnableHit(param1:*) : Boolean
      {
         if(this.health <= 0 || this._state == "dead")
         {
            return false;
         }
         if(param1.getTargetAlignment() == "support")
         {
            if(this.alignment == param1.getAlignment())
            {
               return true;
            }
         }
         else
         {
            if(param1.getTargetAlignment() == "all")
            {
               return true;
            }
            if(this.alignment != param1.getAlignment())
            {
               return true;
            }
         }
         return false;
      }
      
      public function isTargetInHitBox() : Boolean
      {
         var _loc2_:* = undefined;
         var _loc3_:* = undefined;
         var _loc1_:int = int(this.mGF.contUNIT.numChildren);
         _loc3_ = 0;
         while(_loc3_ < _loc1_)
         {
            _loc2_ = this.mGF.contUNIT.getChildAt(_loc3_);
            if(this.clip != _loc2_)
            {
               if(_loc2_.isEnableHit(this.clip))
               {
                  if(this.clip.boxHit.hitTestObject(_loc2_.boxBody))
                  {
                     return true;
                  }
               }
            }
            _loc3_++;
         }
         return false;
      }
      
      public function isEnableDestroy() : Boolean
      {
         if(this._state == "destroy")
         {
            return true;
         }
         return false;
      }
      
      public function isAlignmentAs(param1:String = "") : Boolean
      {
         if(param1 == this.alignment)
         {
            return true;
         }
         return false;
      }
      
      public function isTypeAs(param1:String = "") : Boolean
      {
         if(param1 == this.type)
         {
            return true;
         }
         return false;
      }
      
      public function isStatusActive(param1:String = "") : Boolean
      {
         if(param1 == "rage" && this._timer_rage > 0)
         {
            return true;
         }
         if(param1 == "shield" && this._timer_shield > 0)
         {
            return true;
         }
         if(param1 == "regen" && this._timer_regen > 0)
         {
            return true;
         }
         if(param1 == "burn" && this._timer_burn > 0)
         {
            return true;
         }
         if(param1 == "poison" && this._timer_poison > 0)
         {
            return true;
         }
         if(param1 == "freeze" && this._timer_freeze > 0)
         {
            return true;
         }
         if(param1 == "shock" && this._timer_shock > 0)
         {
            return true;
         }
         return false;
      }
      
      public function isKOED() : Boolean
      {
         if(this.health <= 0)
         {
            return true;
         }
         if(this._state == "dead")
         {
            return true;
         }
         return false;
      }
      
      public function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
               this.clip.stop();
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
            this.clip.play();
         }
         return this._is_paused;
      }
      
      public function castMagic(param1:String = "", param2:int = 0, param3:int = 0, param4:Number = 1) : *
      {
         var _loc5_:* = null;
         var _loc6_:int = param2;
         var _loc7_:int = param3;
         if(this.attack_elemental == "fire")
         {
            _loc5_ = new magic_fire_mc();
         }
         else if(this.attack_elemental == "ice")
         {
            _loc5_ = new magic_ice_mc();
         }
         else if(this.attack_elemental == "thunder")
         {
            _loc5_ = new magic_thunder_mc();
         }
         else if(this.attack_elemental == "poison")
         {
            _loc5_ = new magic_poison_mc();
         }
         else if(this.attack_elemental == "dark")
         {
            _loc5_ = new magic_dark_mc();
         }
         else
         {
            _loc5_ = new magic_dark_mc();
         }
         if(_loc5_)
         {
            if(this.attack_elemental == "thunder")
            {
               _loc6_ = int(this.clip.x);
               _loc7_ = int(this.clip.y);
               _loc5_.init(this.mGF,this.clip,_loc6_,_loc7_,param4);
               if(this.isFaceLeft())
               {
                  _loc5_.scaleX = -_loc5_.scaleX;
               }
            }
            else
            {
               _loc6_ = int(this.clip.getTargetInHitBox());
               _loc7_ = int(this.clip.y);
               if(_loc6_ == 0)
               {
                  if(this.isFaceRight())
                  {
                     _loc6_ = this.clip.x + 250;
                  }
                  else
                  {
                     _loc6_ = this.clip.x - 250;
                  }
               }
               _loc5_.init(this.mGF,this.clip,_loc6_,_loc7_,param4);
               if(this.isFaceLeft())
               {
                  _loc5_.scaleX = -_loc5_.scaleX;
               }
            }
         }
      }
      
      public function castArrow(param1:String = "", param2:int = 0, param3:int = 0, param4:int = 0, param5:Boolean = false) : *
      {
         var _loc11_:* = undefined;
         var _loc6_:* = null;
         var _loc7_:int = param2;
         var _loc8_:int = param3;
         var _loc9_:int = 0;
         var _loc10_:int = 0;
         if(param1 == "SPEAR")
         {
            _loc6_ = new spear_mc();
         }
         else if(param1 == "STONE")
         {
            _loc6_ = new stone_mc();
         }
         else if(param1 == "BOMB")
         {
            _loc6_ = new bomb_mc();
         }
         else if(param1 == "BOMB_FIRE")
         {
            _loc6_ = new bomb_fire_mc();
         }
         else if(param1 == "BOMB_ICE")
         {
            _loc6_ = new bomb_ice_mc();
         }
         else if(param1 == "BOMB_THUNDER")
         {
            _loc6_ = new bomb_thunder_mc();
         }
         else
         {
            _loc6_ = new arrow_mc();
         }
         if(_loc6_)
         {
            if(this.isFaceRight())
            {
               _loc9_ = this.clip.x + 100;
            }
            else
            {
               _loc9_ = this.clip.x - 100;
            }
            _loc10_ = _loc8_ - 10;
            if(param5)
            {
               _loc11_ = this.getTargetChildInHitBox();
               if(_loc11_)
               {
                  _loc9_ = int(_loc11_.x);
                  _loc10_ = _loc11_.y - _loc11_.height * 0.5;
               }
            }
            _loc6_.init(this.mGF,this.bSys,this.clip,_loc7_,_loc8_,_loc9_,_loc10_,param4);
         }
      }
      
      public function commandMove(param1:String = "ally", param2:int = 0, param3:int = 0) : *
      {
         if(this.alignment == param1)
         {
            if(param2 > 0)
            {
               if(this._unit_group == param2)
               {
                  this._x_move_pos = param3 - 50 + Math.random() * 100;
               }
            }
            else
            {
               this._x_move_pos = param3 - 50 + Math.random() * 100;
            }
            if(this.alignment == "ally")
            {
               if(this._x_move_pos > this.bSys.bgMgr.getRightBorder() - 50)
               {
                  this._x_move_pos = this.bSys.bgMgr.getRightBorder() - 100 + Math.random() * 50;
               }
            }
            else if(this._x_move_pos < this.bSys.bgMgr.getLeftBorder() + 50)
            {
               this._x_move_pos = this.bSys.bgMgr.getLeftBorder() + 100 - Math.random() * 50;
            }
            this._x_move_target_pos = this._x_move_pos;
         }
      }
      
      public function commandMoveByGroup(param1:int = 0, param2:int = 0) : *
      {
         this.commandMove(this.alignment,param1,param2);
      }
      
      public function commandAI() : *
      {
         var _loc1_:int = 0;
         if(this.alignment == "ally" && this.type == "npc")
         {
            _loc1_ = this.getEnemyBossPosition();
            if(_loc1_ != 0)
            {
               this.commandMove(this.alignment,this._unit_group,_loc1_);
            }
         }
         else if(this.alignment == "enemy")
         {
            _loc1_ = this.getPlayerHeroPosition();
            if(_loc1_ != 0)
            {
               this.commandMove(this.alignment,this._unit_group,_loc1_);
            }
         }
      }
      
      private function updateTimerStat() : *
      {
         if(this._state == "idle" || this._state == "march" || this._state == "retreat" || this._state == "attack" || this._state == "hit")
         {
            this._timer_burn = Math.max(this._timer_burn - 1,0);
            this._timer_freeze = Math.max(this._timer_freeze - 1,0);
            this._timer_shock = Math.max(this._timer_shock - 1,0);
            this._timer_poison = Math.max(this._timer_poison - 1,0);
            this._timer_stop = Math.max(this._timer_stop - 1,0);
            this._timer_regen = Math.max(this._timer_regen - 1,0);
            this._timer_rage = Math.max(this._timer_rage - 1,0);
            this._timer_shield = Math.max(this._timer_shield - 1,0);
            if(this._lock_rage)
            {
               this._timer_rage = 999;
            }
            if(this._lock_shield)
            {
               this._timer_shield = 999;
            }
            if(this._lock_regen)
            {
               this._timer_regen = 999;
            }
            if(this._lock_burn)
            {
               this._timer_burn = 999;
            }
            if(this._lock_poison)
            {
               this._timer_poison = 999;
            }
         }
         if(this._state == "dead" || this._state == "win" || this._state == "lose")
         {
            this._timer_burn = 0;
            this._timer_freeze = 0;
            this._timer_shock = 0;
            this._timer_poison = 0;
            this._timer_stop = 0;
            this._timer_regen = 0;
            this._timer_rage = 0;
            this._timer_shield = 0;
         }
         if(this.type == "object")
         {
            this._timer_burn = 0;
            this._timer_freeze = 0;
            this._timer_shock = 0;
            this._timer_poison = 0;
            this._timer_stop = 0;
            this._timer_regen = 0;
            this._timer_rage = 0;
            this._timer_shield = 0;
         }
         if(this._state == "idle" || this._state == "march" || this._state == "retreat" || this._state == "hit")
         {
            this._timer_wait_action = Math.max(this._timer_wait_action - 1,0);
         }
         if(this._state == "idle" && this.type != "object")
         {
            this._timer_regen_counter = Math.max(this._timer_regen_counter - 1,0);
            if(this._timer_regen_counter <= 0)
            {
               this._timer_regen_counter = 24;
               this.setRecover(10);
            }
         }
         if(this.health_regen > 0)
         {
            this._timer_regen_counter2 = Math.max(this._timer_regen_counter2 - 1,0);
            if(this._timer_regen_counter2 <= 0)
            {
               this._timer_regen_counter2 = 24 * 5;
               this.setDamageHeal(this.health_regen);
            }
         }
         if(this._timer_burn > 0)
         {
            this._timer_burn = Math.max(this._timer_burn - 1,0);
            if(this._timer_burn % 60 == 0)
            {
               this.setDamageBurn(this._damage_burn + Math.random() * this._damage_burn * 0.2);
            }
         }
         if(this._timer_poison > 0)
         {
            this._timer_poison = Math.max(this._timer_poison - 1,0);
            if(this._timer_poison % 60 == 0)
            {
               this.setDamagePoison(this._damage_poison + Math.random() * this._damage_poison * 0.2);
            }
         }
         if(this._timer_regen > 0)
         {
            this._timer_regen = Math.max(this._timer_regen - 1,0);
            if(this._timer_regen % 60 == 0)
            {
               this.setDamageHeal(this.health_max * 0.05);
            }
         }
         if(this._timer_burn > 0)
         {
            if(this.clip.transform.colorTransform != this.colorTransformBurn)
            {
               this.clip.transform.colorTransform = this.colorTransformBurn;
            }
         }
         else if(this._timer_poison > 0)
         {
            if(this.clip.transform.colorTransform != this.colorTransformPoison)
            {
               this.clip.transform.colorTransform = this.colorTransformPoison;
            }
         }
         else if(this._timer_freeze > 0)
         {
            if(this.clip.transform.colorTransform != this.colorTransformFreeze)
            {
               this.clip.transform.colorTransform = this.colorTransformFreeze;
            }
         }
         else if(this._timer_shock > 0)
         {
            if(this.clip.transform.colorTransform != this.colorTransformShock)
            {
               this.clip.transform.colorTransform = this.colorTransformShock;
            }
         }
         else if(this._timer_rage > 0)
         {
            if(this.clip.transform.colorTransform != this.colorTransformRage)
            {
               this.clip.transform.colorTransform = this.colorTransformRage;
            }
         }
         else if(this._timer_shield > 0)
         {
            if(this.clip.transform.colorTransform != this.colorTransformShield)
            {
               this.clip.transform.colorTransform = this.colorTransformShield;
            }
         }
         else if(this._timer_regen > 0)
         {
            if(this.clip.transform.colorTransform != this.colorTransformRegen)
            {
               this.clip.transform.colorTransform = this.colorTransformRegen;
            }
         }
         else if(this.clip.transform.colorTransform != this.colorTransformDefault)
         {
            this.clip.transform.colorTransform = this.colorTransformDefault;
         }
         if(this.alignment == "ally")
         {
            if(this.clip.x > this._border_x)
            {
               this.clip.x = this._border_x;
            }
         }
         else if(this.alignment == "enemy")
         {
            if(this.clip.x < this._border_x)
            {
               this.clip.x = this._border_x;
            }
         }
         if(this.alignment == "ally")
         {
            if(this.bSys.x_fog < this.clip.x)
            {
               this.bSys.x_fog = this.clip.x;
            }
         }
      }
      
      private function updateStateIdle() : *
      {
         var _loc1_:int = 0;
         if(this.health <= 0)
         {
            this._state = "dead";
            return;
         }
         if(this.clip.currentLabel == "standby")
         {
            if(this.clip.x != this._x_move_pos)
            {
               if(this.alignment == "ally")
               {
                  if(this.clip.x > this._x_move_pos)
                  {
                     this._state = "retreat";
                     return;
                  }
               }
               else if(this.clip.x < this._x_move_pos)
               {
                  this._state = "retreat";
                  return;
               }
            }
         }
         if(this.clip.currentLabel == "standby" || this.clip.currentLabel == "move")
         {
            if(this._timer_wait_action <= 0)
            {
               if(this.isTargetInHitBox())
               {
                  this._state = "attack";
                  return;
               }
               _loc1_ = this.getTargetInSightRange();
               if(_loc1_ != 0)
               {
                  this._x_move_pos = _loc1_;
               }
               else
               {
                  this._x_move_pos = this._x_move_target_pos;
               }
               this._timer_wait_action = 12;
               return;
            }
         }
         if(this.clip.currentLabel == "standby")
         {
            if(this.clip.x != this._x_move_pos)
            {
               if(this.alignment == "ally")
               {
                  if(this.clip.x < this._x_move_pos)
                  {
                     this._state = "march";
                     return;
                  }
               }
               else if(this.clip.x > this._x_move_pos)
               {
                  this._state = "march";
                  return;
               }
            }
         }
         if(this.clip.currentLabel == "move")
         {
            this.clip.gotoAndPlay("standby");
         }
         if(this.clip.currentLabel == "standby")
         {
            if(this.alignment == "ally")
            {
               this.faceRight();
            }
            else
            {
               this.faceLeft();
            }
         }
      }
      
      private function updateStateMarch() : *
      {
         if(this.enable_move == false)
         {
            this._state = "idle";
            return;
         }
         if(this.health <= 0)
         {
            this._state = "dead";
            return;
         }
         if(this.clip.currentLabel == "standby" || this.clip.currentLabel == "move")
         {
            if(this._timer_wait_action <= 0)
            {
               if(this.isTargetInHitBox())
               {
                  this._state = "attack";
                  return;
               }
               if(this.clip.currentLabel == "standby")
               {
                  this.clip.gotoAndPlay("move");
               }
               this._timer_wait_action = 12;
            }
         }
         if(currentLabel == "move")
         {
            if(this.alignment == "ally")
            {
               if(this.clip.x < this._x_move_pos)
               {
                  this.faceRight();
                  this.clip.x = Math.min(this.clip.x + this.speed,this._x_move_pos);
               }
               else
               {
                  this._state = "idle";
               }
            }
            else if(this.clip.x > this._x_move_pos)
            {
               this.faceLeft();
               this.clip.x = Math.max(this.clip.x - this.speed,this._x_move_pos);
            }
            else
            {
               this._state = "idle";
            }
         }
      }
      
      private function updateStateRetreat() : *
      {
         if(this.enable_move == false)
         {
            this._state = "idle";
            return;
         }
         if(this.health <= 0)
         {
            this._state = "dead";
            return;
         }
         if(this.clip.currentLabel == "standby")
         {
            this.clip.gotoAndPlay("move");
         }
         if(currentLabel == "move")
         {
            if(this.alignment == "ally")
            {
               if(this.clip.x > this._x_move_pos)
               {
                  this.faceLeft();
                  this.clip.x = Math.max(this.clip.x - this.speed,this._x_move_pos);
               }
               else
               {
                  this._state = "idle";
               }
            }
            else if(this.clip.x < this._x_move_pos)
            {
               this.faceRight();
               this.clip.x = Math.min(this.clip.x + this.speed,this._x_move_pos);
            }
            else
            {
               this._state = "idle";
            }
         }
         if(this.clip.currentLabel == "standby" || this.clip.currentLabel == "move")
         {
            if(this._timer_wait_action <= 0)
            {
               if(this.isTargetInHitBox())
               {
                  this._state = "attack";
                  return;
               }
               this._timer_wait_action = 12;
            }
         }
      }
      
      private function updateStateAttack() : *
      {
         if(this.health <= 0)
         {
            this._state = "dead";
            return;
         }
         if(this.clip.currentLabel == "standby" || this.clip.currentLabel == "move")
         {
            this.clip.gotoAndPlay("attack");
            this._timer_wait_action = this.wait_action * 24 + Math.random() * 24;
            this._state = "idle";
         }
      }
      
      private function updateStateHit() : *
      {
         if(this.alignment == "ally")
         {
            if(this.clip.x < this.bSys.bgMgr.getLeftBorder() + 50)
            {
               this._vx = 0;
            }
         }
         else if(this.clip.x > this.bSys.bgMgr.getRightBorder() - 50)
         {
            this._vx = 0;
         }
         if(this.clip.y < this._y_floor)
         {
            if(this.clip.currentLabel != "fly")
            {
               this.clip.gotoAndPlay("fly");
            }
            if(this.clip.y > this._y_floor - this.clip.boxBody.height * 0.5 && this._vy > 0)
            {
               this.clip.y = this._y_floor;
               this.clip.rotation = 0;
               this.clip.gotoAndPlay("recover");
               this._state = "idle";
               if(this.unit_size == "small")
               {
                  this.mGF.soundMgr.playSoundEffect("hit_landing",1);
               }
               else if(this.unit_size == "medium")
               {
                  this.mGF.soundMgr.playSoundEffect("hit_landing2",0.6);
               }
               else
               {
                  this.mGF.soundMgr.playSoundEffect("hit_landing2",1);
               }
            }
            else
            {
               this._vx *= this._friction;
               this._vy += this._gravity;
               this._vr *= this._friction;
               this.clip.x += this._vx;
               this.clip.y += this._vy;
               this.clip.rotation += this._vr;
            }
            return;
         }
         if(this._timer_freeze > 0 || this._timer_shock > 0)
         {
            if(this.clip.currentLabel != "hit_stun")
            {
               this.clip.gotoAndPlay("hit_stun");
            }
         }
         if(this.clip.currentLabel == "hit_stun")
         {
            if(this._timer_freeze <= 0 && this._timer_shock <= 0)
            {
               this.clip.gotoAndPlay("standby");
            }
         }
         if(this.clip.currentLabel == "hit")
         {
            if(this._vx != 0)
            {
               this._vx *= this._friction;
               this.clip.x += this._vx;
            }
         }
         else if(this.clip.currentLabel == "hit_stun")
         {
            if(this._vx != 0)
            {
               this._vx = this._vx * this._friction * 0.6;
               this.clip.x += this._vx;
            }
         }
         if(this.clip.currentLabel == "standby" || this.clip.currentLabel == "move")
         {
            if(this.health < 0)
            {
               this._state = "dead";
               return;
            }
         }
         if(this.clip.currentLabel == "standby")
         {
            this._state = "idle";
            return;
         }
         if(this.clip.currentLabel == "dead")
         {
            this._state = "dead";
            return;
         }
      }
      
      private function updateStateDead() : *
      {
         if(this.clip.currentLabel == "standby" || this.clip.currentLabel == "move" || this.clip.currentLabel == "hit" || this.clip.currentLabel == "hit_stun")
         {
            this.clip.gotoAndPlay("dead");
         }
         if(this.clip.currentLabel == "dead")
         {
            if(this._vx != 0)
            {
               this._vx = this._vx * this._friction * 0.6;
               this.clip.x += this._vx;
            }
         }
         if(this.clip.currentFrame == this.clip.totalFrames - 1)
         {
            this.setEffect("bloodsplat");
         }
         if(this.clip.currentFrame == this.clip.totalFrames)
         {
            if(this.alignment == "enemy")
            {
               this.mGF.datMgr.registerTotalKill();
               this.bSys.battle_enemy_kill += 1;
               if(this.type == "boss")
               {
                  this.bSys.battle_enemy_kill += 10;
               }
               if(this.type == "boss")
               {
                  this.bSys.battle_boss_kill += 1;
                  trace("BOSS DEFEATET !!");
               }
            }
            this._state = "destroy";
            return;
         }
      }
      
      private function updateStateWin() : *
      {
      }
      
      private function updateStateLose() : *
      {
      }
      
      public function update() : *
      {
         switch(this._state)
         {
            case "idle":
               this.updateStateIdle();
               break;
            case "march":
               this.updateStateMarch();
               break;
            case "retreat":
               this.updateStateRetreat();
               break;
            case "attack":
               this.updateStateAttack();
               break;
            case "hit":
               this.updateStateHit();
               break;
            case "dead":
               this.updateStateDead();
               break;
            case "win":
               this.updateStateWin();
               break;
            case "lose":
               this.updateStateLose();
         }
         this.updateTimerStat();
         this.updateHealthBar();
      }
      
      public function showHealthBar() : *
      {
         if(this.clipHealth == null)
         {
            if(this.alignment == "ally")
            {
               this.clipHealth = new player_hbar_mc();
            }
            else
            {
               this.clipHealth = new enemy_hbar_mc();
            }
            this.clip.addChild(this.clipHealth);
            this.clipHealth.y = -(this.clip.boxBody.height + 10);
         }
      }
      
      public function removeHealthBar() : *
      {
         if(this.clipHealth)
         {
            this.clip.removeChild(this.clipHealth);
            this.clipHealth = null;
         }
      }
      
      public function updateHealthBar() : *
      {
         if(this.mGF.datMgr.opt_show_health_bar >= 1)
         {
            this.showHealthBar();
         }
         else
         {
            this.removeHealthBar();
         }
         if(this.clipHealth)
         {
            if(this.clip.currentLabel == "fly" || this.clip.currentLabel == "dead")
            {
               this.clipHealth.visible = false;
            }
            else
            {
               this.clipHealth.visible = true;
            }
            this.clipHealth.bar.scaleX = this.health / this.health_max;
            if(this.isFaceLeft())
            {
               this.clipHealth.scaleX = 1;
            }
            else if(this.isFaceRight())
            {
               this.clipHealth.scaleX = -1;
            }
            if(this.clip.boxBody.height * Math.abs(this.clip.scaleX) > 300)
            {
               this.clipHealth.y = -(this.clip.boxBody.height * 0.5);
            }
         }
      }
      
      private function faceLeft() : *
      {
         this.clip.scaleX = Math.abs(this.clip.scaleX) * this._invert_x;
      }
      
      private function faceRight() : *
      {
         this.clip.scaleX = Math.abs(this.clip.scaleX) * -1 * this._invert_x;
      }
      
      public function isFaceLeft() : Boolean
      {
         if(this.clip.scaleX * this._invert_x > 0)
         {
            return true;
         }
         return false;
      }
      
      public function isFaceRight() : Boolean
      {
         if(this.clip.scaleX * this._invert_x < 0)
         {
            return true;
         }
         return false;
      }
      
      public function adjustBorderAllUnit() : *
      {
         var _loc2_:* = undefined;
         var _loc3_:* = undefined;
         var _loc1_:int = int(this.mGF.contUNIT.numChildren);
         _loc3_ = 0;
         while(_loc3_ < _loc1_)
         {
            _loc2_ = this.mGF.contUNIT.getChildAt(_loc3_);
            _loc2_.adjustBorderUnit(_loc2_);
            _loc3_++;
         }
      }
      
      public function adjustBorderUnit(param1:*) : *
      {
         var _loc5_:* = undefined;
         var _loc6_:* = undefined;
         var _loc2_:* = param1;
         var _loc3_:int = 0;
         if(_loc2_.getAlignment() == "ally")
         {
            _loc3_ = int(this.bSys.bgMgr.getRightBorder());
         }
         else
         {
            _loc3_ = 0;
         }
         if(_loc2_.isTypeAs("object"))
         {
            _loc2_.setBorder(_loc3_);
            return;
         }
         var _loc4_:int = int(this.mGF.contUNIT.numChildren);
         _loc6_ = 0;
         while(_loc6_ < _loc4_)
         {
            _loc5_ = this.mGF.contUNIT.getChildAt(_loc6_);
            if(_loc2_ != _loc5_)
            {
               if(Boolean(_loc5_.isTypeAs("object")) && _loc5_.isKOED() == false)
               {
                  if(_loc2_.getAlignment() == "ally")
                  {
                     if(_loc5_.getAlignment() == "enemy")
                     {
                        if(_loc2_.x < _loc5_.x)
                        {
                           if(_loc3_ > _loc5_.x - _loc5_.boxBody.width * 0.5)
                           {
                              _loc3_ = _loc5_.x - _loc5_.boxBody.width * 0.5;
                           }
                        }
                     }
                  }
                  else if(_loc2_.getAlignment() == "enemy")
                  {
                     if(_loc5_.getAlignment() == "ally")
                     {
                        if(_loc2_.x > _loc5_.x)
                        {
                           if(_loc3_ < _loc5_.x + _loc5_.boxBody.width * 0.5)
                           {
                              _loc3_ = _loc5_.x + _loc5_.boxBody.width * 0.5;
                           }
                        }
                     }
                  }
               }
            }
            _loc6_++;
         }
         _loc2_.setBorder(_loc3_);
      }
      
      public function getZDepth() : int
      {
         return this._y_floor;
      }
      
      private function zSorting(param1:*, param2:*) : int
      {
         if(param1.getZDepth() < param2.getZDepth())
         {
            return -1;
         }
         if(param1.getZDepth() > param2.getZDepth())
         {
            return 1;
         }
         return 0;
      }
      
      private function sortUnitObjectDepth() : *
      {
         var _loc2_:Boolean = false;
         var _loc5_:DisplayObject = null;
         var _loc1_:int = int(this.mGF.contUNIT.numChildren);
         if(_loc1_ < 2)
         {
            return false;
         }
         var _loc3_:Array = new Array(_loc1_);
         var _loc4_:int = -1;
         while(++_loc4_ < _loc1_)
         {
            _loc3_[_loc4_] = this.mGF.contUNIT.getChildAt(_loc4_);
         }
         _loc3_.sort(this.zSorting);
         _loc4_ = -1;
         while(++_loc4_ < _loc1_)
         {
            _loc5_ = DisplayObject(_loc3_[_loc4_]);
            if(_loc4_ != this.mGF.contUNIT.getChildIndex(_loc5_))
            {
               this.mGF.contUNIT.setChildIndex(_loc5_,_loc4_);
            }
         }
      }
   }
}

